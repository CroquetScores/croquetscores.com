//! How a page of the help, written in Markdown among the files of docs/help, becomes a page of
//! the site (`help_pages.feature`).
//!
//! The pages name each other by the file they are written in and show their pictures by where
//! they sit among the files, because that is how they read where they are written, in an editor
//! or on GitHub. On the site neither means anything, so each is turned into where the page or
//! the picture is found.
//!
//! A page also says which pages it links to, which pictures it shows, and when a page of what's
//! new was released, for the build of the help (`help_build.rs`) to check and to write beside it.

use pulldown_cmark::{CowStr, Event, HeadingLevel, LinkType, Tag, TagEnd};

use crate::markdown::{as_markdown_it_reads, read_as_markdown_it};

/// Where the help is read from.
pub const HELP_PATH: &str = "/help";

/// Where the pictures of the help are read from, whatever language the page is in. A page names
/// its pictures beneath it with no language, and the site puts in the tag of the language the
/// page is shown in before it is drawn, so that a picture is asked for as `<tag>/<name>`
/// (public/help.rs).
pub const HELP_IMAGES_PATH: &str = "/help/images";

/// A page of the help as the site shows it and as the help is searched by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvertedHelpPage {
    /// The first heading, which is what the page is called.
    pub title: String,
    /// The page, as the HTML of its article.
    pub html: String,
    /// Every heading, in the order written, as the words it says.
    pub headings: Vec<String>,
    /// What is written under the headings, as the words it says and no markup.
    pub text: String,
    /// Where the pages it links to are, as the help names them: "" is the first.
    pub pages_linked_to: Vec<String>,
    /// Where the pictures it shows are, as the help names them beneath its folder of pictures.
    pub images_shown: Vec<String>,
    /// The date, as 2026-10-13, a page of what's new says it was released, by a second level
    /// heading "Released 2026-10-13"; nothing where it says none.
    pub released: Option<String>,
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
#[must_use]
pub fn help_image_name(resolved: &str) -> String {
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
#[must_use]
pub fn help_page_name(resolved: &str) -> &str {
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

/// Where a link written in a page in `folder` leads on the site, and the page it leads to as the
/// help names it.
fn page_address(folder: &str, written: &str) -> (String, String) {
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
    (address, name.to_owned())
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

/// The pages a page links to and the pictures it shows, as the help names them.
#[derive(Default)]
struct Reached {
    pages: Vec<String>,
    images: Vec<String>,
}

/// The page as the run of things written in it, with each tag shown as written, each link and
/// picture turned into where it is found, and each bookmark taken out of its heading's words.
fn read<'page>(source: &'page str, folder: &str, reached: &mut Reached) -> Vec<Event<'page>> {
    let mut events: Vec<Event<'page>> = Vec::new();
    let mut heading: Option<usize> = None;
    // The last run of words, as it was written.
    let mut last_words = "";

    for (event, range) in read_as_markdown_it(source) {
        let as_written = &source[range];
        if matches!(event, Event::Text(_)) {
            last_words = as_written;
        }
        match event {
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                // An email address written as a link is told by its kind and has no scheme
                // of its own to be told by.
                let stays = link_type == LinkType::Email || is_elsewhere(&dest_url);
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: if stays {
                        dest_url
                    } else {
                        let (address, name) = page_address(folder, &dest_url);
                        reached.pages.push(name);
                        address.into()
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
                events.push(Event::Start(Tag::Image {
                    link_type,
                    dest_url: if is_elsewhere(&dest_url) {
                        dest_url
                    } else {
                        let name = help_image_name(&resolved(folder, &dest_url));
                        let address = format!("{HELP_IMAGES_PATH}/{name}");
                        reached.images.push(name);
                        address.into()
                    },
                    title,
                    id,
                }));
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

/// The date a heading says a page was released, where it is "Released " and a date written as
/// 2026-10-13 and nothing else. Read from a heading rather than from a line of its own, so that
/// the date is on the page for a reader as well as for the alert: the page says what it is, and
/// the alert goes by what the page says.
fn released_by(heading: &str) -> Option<&str> {
    let date = heading.strip_prefix("Released ")?;
    let is_date = date.len() == "2026-10-13".len()
        && date.char_indices().all(|(at, character)| {
            if at == 4 || at == 7 {
                character == '-'
            } else {
                character.is_ascii_digit()
            }
        });
    is_date.then_some(date)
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
    /// Whether the heading being gone through is of the second level, which is where a page of
    /// what's new says when it was released.
    in_second_heading: bool,
    released: Option<String>,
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
            if self.in_second_heading && self.released.is_none() {
                self.released = released_by(&words).map(str::to_owned);
            }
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
            Event::Start(Tag::Heading { level, .. }) => {
                self.end_run();
                self.headings_begun += 1;
                self.in_heading = true;
                self.in_second_heading = *level == HeadingLevel::H2;
            }
            Event::End(TagEnd::Heading(_)) => {
                self.end_run();
                self.in_heading = false;
                self.in_second_heading = false;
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
///
/// # Panics
///
/// Where the Markdown of the page holds markup that does not begin with a tag, as
/// `as_markdown_it_reads` says, which is never so in practice.
#[must_use]
pub fn convert_help_page(source: &str, page_path: &str) -> ConvertedHelpPage {
    let source = as_markdown_it_reads(source);
    let mut reached = Reached::default();
    let events = read(&source, folder_of(page_path), &mut reached);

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
        pages_linked_to: reached.pages,
        images_shown: reached.images,
        released: words.released,
    }
}
