//! The walk through the guide for tournament managers, in one language, taking each picture at
//! the moment the guide describes it: the "Spring Open", played by single players, and then the
//! "Trans-Tasman Tests", played by teams, each created through the admin's own forms and dialogs
//! as a manager creates one, with the "Autumn Golf" between them for a score in Advantage Golf
//! Croquet. The port of the walk in `scripts/help-screenshots.mjs`, with its
//! example names and scores, which are the same in every language so that a picture in one can be
//! held beside another's.
//!
//! Fields are found by the ids the forms give them, which are the same in every language, and
//! buttons and tabs by what the language says on them ([`Words`]).

// Each part of the walk in a module of its own, beside what every part of it does here.
mod autumn_golf;
mod people;
mod spring_open_competitions;
mod spring_open_players;
mod spring_open_scores;
mod trans_tasman;

use std::path::Path;
use std::time::Duration;

use playwright_rs::protocol::{
    AriaRole, BrowserContextOptions, Cookie, FilterOptions, GetByRoleOptions, Locator, Page,
    Viewport,
};
use playwright_rs::{Browser, BrowserContext, ScreenshotOptions, SelectOption, WaitUntil};

use super::pictures::{Pictures, STANDARD};
use super::words::Words;

/// The password every account of the walk is given.
pub const PASSWORD: &str = "correct horse battery staple";

/// The manager who creates the Spring Open.
pub const MANAGER: &str = "manager@example.com";

/// The manager who creates the Trans-Tasman Tests, an account of its own so that the admin's list
/// holds only it, as the guide's picture of the list does.
pub const TEAMS_MANAGER: &str = "teams@example.com";

/// The manager who creates the Autumn Golf, an account of its own so that no other picture's list
/// holds it.
pub const ADVANTAGE_MANAGER: &str = "golf@example.com";

/// Every account the walk signs in as or names, and what each is called.
pub const ACCOUNTS: [(&str, &str); 5] = [
    (MANAGER, "Sam Someone"),
    ("alex@example.com", "Alex Another"),
    ("chris@example.com", "Chris Third"),
    (TEAMS_MANAGER, "Terry Teams"),
    (ADVANTAGE_MANAGER, "Gale Golf"),
];

const DIALOG: &str = "dialog[open]";
const PANEL: &str = ".panel";
const SPRING_OPEN: &str = "/admin/2026/ac/spring-open";
const TRANS_TASMAN: &str = "/admin/2026/ac/trans-tasman-tests";

// The window every picture is taken in, and the shorter one whole pages are laid out in, since a
// page shorter than the window is drawn as tall as the window.
const TALL: Viewport = Viewport {
    width: 1000,
    height: 1400,
};
const SHORT: Viewport = Viewport {
    width: 1000,
    height: 800,
};

/// Why the walk stopped before its end.
#[derive(Debug)]
pub enum Stop {
    /// Every picture asked for has been taken.
    Done,
    /// A step failed, as Playwright or the file system said.
    Failed(String),
}

impl From<playwright_rs::Error> for Stop {
    fn from(failure: playwright_rs::Error) -> Self {
        Self::Failed(first_line(&failure.to_string()))
    }
}

impl From<std::io::Error> for Stop {
    fn from(failure: std::io::Error) -> Self {
        Self::Failed(first_line(&failure.to_string()))
    }
}

// What a failure is said by: its first line, since Playwright's go on to say every step it took.
fn first_line(said: &str) -> String {
    said.lines().next().unwrap_or_default().to_owned()
}

type Step = Result<(), Stop>;

/// What a picture is taken of.
enum Target {
    /// One thing on a page.
    Element(Locator),
    /// The window, as far as it reaches.
    Window(Page),
    /// The whole of the page, however far it reaches.
    Whole(Page),
}

/// One language's walk.
pub struct Walk {
    browser: Browser,
    base_url: String,
    folder: String,
    tag: &'static str,
    words: Words,
    pictures: Pictures,
    page: Page,
}

impl std::fmt::Debug for Walk {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Walk")
            .field("base_url", &self.base_url)
            .field("folder", &self.folder)
            .field("tag", &self.tag)
            .finish_non_exhaustive()
    }
}

/// What a language's walk is given.
#[derive(Debug)]
pub struct Walking<'a> {
    /// The browser it opens its windows in.
    pub browser: &'a Browser,
    /// Where the site is, with no slash after.
    pub base_url: &'a str,
    /// The language's folder of `src/help`.
    pub folder: &'a str,
    /// What the site calls the language.
    pub tag: &'static str,
    /// What the language says.
    pub words: Words,
    /// The directory the language's folder is written beneath.
    pub out: &'a Path,
    /// The names of the only pictures to take, where some were named.
    pub only: Option<&'a [String]>,
}

/// Walks the guide in one language, taking its pictures, and answers the pictures asked for that
/// were not taken. A step that fails is said and walked past, so that one picture's trouble does
/// not hide what is wrong with the ones after it; only what everything after it stands on, signing
/// in and creating the Spring Open with its players and competitions, stops the walk.
///
/// # Errors
///
/// Where a step that everything after it stands on fails, saying why.
pub async fn walk(walking: Walking<'_>) -> Result<Vec<String>, String> {
    let context = new_context(walking.browser, walking.base_url, walking.tag)
        .await
        .map_err(|failure| format!("A browser window would not open: {failure}"))?;
    let page = context
        .new_page()
        .await
        .map_err(|failure| format!("A browser window would not open: {failure}"))?;
    let mut walk = Walk {
        browser: walking.browser.clone(),
        base_url: walking.base_url.to_owned(),
        folder: walking.folder.to_owned(),
        tag: walking.tag,
        words: walking.words,
        pictures: Pictures::new(walking.out, walking.folder, walking.only),
        page,
    };
    // Asked only for names that are no picture of the guide, there is nothing to walk for.
    let walked = if walk.pictures.all_taken() {
        Err(Stop::Done)
    } else {
        walk.everything().await
    };
    let _ = context.close().await;
    match walked {
        Ok(()) | Err(Stop::Done) => Ok(walk.pictures.not_taken()),
        Err(Stop::Failed(why)) => Err(why),
    }
}

/// A browser window of its own, asking for the language with `tag`, with the one typeface every
/// picture is drawn in. The site's own stack asks the machine for its system font, which is
/// different on each machine and wide on some, so text would wrap where the English pictures'
/// did not. It is set by script on the page's root and not in a style element, which the site's
/// content security policy refuses, leaving the pictures in the machine's font with nothing said.
async fn new_context(
    browser: &Browser,
    base_url: &str,
    tag: &str,
) -> playwright_rs::Result<BrowserContext> {
    // The face for the scripts Ubuntu Sans has no letters for. Named, since the machine's own
    // choice among the faces for a script is the first it finds, which can be a serif.
    let script_font = if tag == "ar-EG" {
        "\"Noto Sans Arabic\""
    } else {
        "\"Noto Sans\""
    };
    let context = browser
        .new_context_with_options(
            BrowserContextOptions::builder()
                .base_url(base_url.to_owned())
                .viewport(TALL)
                .locale(tag.to_owned())
                .color_scheme("light".to_owned())
                .device_scale_factor(1.0)
                .javascript_enabled(true)
                .build(),
        )
        .await?;
    context
        .add_cookies(&[Cookie::new("language", tag).url(base_url)])
        .await?;
    context
        .add_init_script(&format!(
            r#"document.addEventListener("DOMContentLoaded", () => {{
                document.documentElement.style.setProperty(
                    "--font-body",
                    '"Ubuntu Sans", {script_font}, system-ui, sans-serif',
                );
            }});"#
        ))
        .await?;
    Ok(context)
}

/// Signs `page` in as the account with `email_address`, the way a reader signs in.
async fn sign_in(page: &Page, base_url: &str, email_address: &str) -> Step {
    page.goto(&format!("{base_url}/account/sign-in"), None)
        .await?;
    page.locator("input[name=emailAddress]")
        .fill(email_address, None)
        .await?;
    page.locator("input[name=password]")
        .fill(PASSWORD, None)
        .await?;
    // The form's own button, since where Google sign-in is set up the page has another submit
    // button ahead of it.
    page.locator("form:has(input[name=password]) button[type=submit]")
        .click(None)
        .await?;
    page.wait_for_load_state(Some(WaitUntil::NetworkIdle))
        .await?;
    Ok(())
}

fn named(name: &str) -> GetByRoleOptions {
    GetByRoleOptions::default().name(name).exact(true)
}

fn containing(text: &str) -> FilterOptions {
    FilterOptions::default().has_text(text)
}

async fn settle() {
    tokio::time::sleep(Duration::from_millis(300)).await;
}

impl Walk {
    // Addresses and finding things.

    async fn goto(&self, path: &str) -> Step {
        self.page
            .goto(&format!("{}{path}", self.base_url), None)
            .await?;
        Ok(())
    }

    async fn wait_for(&self, selector: &str) -> Step {
        self.page.locator(selector).first().wait_for(None).await?;
        Ok(())
    }

    async fn wait_for_url(&self, glob: &str) -> Step {
        self.page.wait_for_url(glob, None).await?;
        Ok(())
    }

    fn button(&self, key: &str) -> Locator {
        self.page
            .get_by_role(AriaRole::Button, Some(named(&self.words.say(key))))
    }

    fn tab(&self, key: &str) -> Locator {
        self.page
            .get_by_role(AriaRole::Tab, Some(named(&self.words.say(key))))
    }

    fn in_dialog(&self, key: &str) -> Locator {
        self.page
            .locator(DIALOG)
            .get_by_role(AriaRole::Button, Some(named(&self.words.say(key))))
    }

    // A row of the panel, of a list or a table, holding `text`.
    fn row(&self, text: &str) -> Locator {
        self.page
            .locator(format!("{PANEL} :is(li, tr, .row)"))
            .filter(containing(text))
            .first()
    }

    fn row_button(&self, text: &str, key: &str) -> Locator {
        self.row(text)
            .get_by_role(AriaRole::Button, Some(named(&self.words.say(key))))
    }

    // What is a tab on one screen is a button on another.
    fn tab_or_button(&self, key: &str) -> Locator {
        self.tab(key).or_(&self.button(key)).first()
    }

    async fn fill(&self, selector: &str, value: &str) -> Step {
        self.page.locator(selector).fill(value, None).await?;
        Ok(())
    }

    async fn choose(&self, selector: &str, option: SelectOption) -> Step {
        self.page
            .locator(selector)
            .select_option(option, None)
            .await?;
        Ok(())
    }

    async fn choose_value(&self, selector: &str, value: &str) -> Step {
        self.choose(selector, SelectOption::Value(value.to_owned()))
            .await
    }

    async fn choose_label(&self, selector: &str, label: &str) -> Step {
        self.choose(selector, SelectOption::Label(label.to_owned()))
            .await
    }

    async fn click(locator: &Locator) -> Step {
        locator.click(None).await?;
        Ok(())
    }

    async fn set_viewport(&self, viewport: Viewport) -> Step {
        self.page.set_viewport_size(viewport).await?;
        Ok(())
    }

    // Cancel where the dialog has one, and OK where it only tells.
    async fn close_dialog(&self) -> Step {
        let way = self
            .in_dialog("admin.modal.cancel")
            .or_(&self.in_dialog("admin.modal.ok"))
            .first();
        Self::click(&way).await?;
        settle().await;
        Ok(())
    }

    // Taking pictures.

    fn dialog(&self) -> Target {
        Target::Element(self.page.locator(DIALOG).first())
    }

    fn panel(&self) -> Target {
        Target::Element(self.page.locator(PANEL).first())
    }

    fn window(&self) -> Target {
        Target::Window(self.page.clone())
    }

    async fn shoot(&mut self, kind: &'static str, name: &'static str, target: Target) -> Step {
        if !self.pictures.wanted(kind, name) {
            return Ok(());
        }
        let path = self.pictures.path(kind, name)?;
        let picture = match target {
            Target::Element(locator) => locator.screenshot(None).await?,
            Target::Window(page) => page.screenshot(None).await?,
            Target::Whole(page) => {
                page.screenshot(ScreenshotOptions::builder().full_page(true).build())
                    .await?
            }
        };
        tokio::fs::write(&path, picture).await?;
        println!("{}: {kind}/{name}", self.folder);
        if self.pictures.taken(kind, name) {
            Err(Stop::Done)
        } else {
            Ok(())
        }
    }

    // The whole page, laid out in a window of the height the pictures were made in.
    async fn whole_page(&mut self, kind: &'static str, name: &'static str) -> Step {
        let before = self.page.viewport_size().unwrap_or(TALL);
        self.set_viewport(SHORT).await?;
        let page = self.page.clone();
        let shot = self.shoot(kind, name, Target::Whole(page)).await;
        // Put back whatever the picture came to, so that a failure walked past leaves the pictures
        // after it in the window they are taken in.
        self.set_viewport(before).await?;
        shot
    }

    // A step that fails is said and walked past; every picture asked for having been taken is
    // passed on, since it ends the walk.
    fn said(&self, label: &str, outcome: Step) -> Step {
        match outcome {
            Err(Stop::Failed(why)) => {
                println!("{}: {label} FAILED: {why}", self.folder);
                Ok(())
            }
            other => other,
        }
    }

    async fn everything(&mut self) -> Step {
        self.standard().await?;
        self.advantage().await?;
        self.teams().await
    }

    // The Spring Open.

    async fn standard(&mut self) -> Step {
        sign_in(&self.page, &self.base_url, MANAGER).await?;
        self.new_spring_open().await?;
        self.players().await?;
        let outcome = self.archive_lee().await;
        self.said("archive Lee", outcome)?;
        let outcome = self.add_pair().await;
        self.said("add pair", outcome)?;
        let outcome = self.edit_player().await;
        self.said("edit player", outcome)?;
        self.competitions().await?;
        let outcome = self.archive_consolation().await;
        self.said("archive Consolation", outcome)?;
        let outcome = self.whole_page(STANDARD, "tournament-page").await;
        self.said("tournament page", outcome)?;
        let outcome = self.notes(STANDARD, SPRING_OPEN, &SPRING_OPEN_NOTES).await;
        self.said("notes", outcome)?;
        let outcome = self.block_a_players().await;
        self.said("block A players", outcome)?;
        let outcome = self.add_several().await;
        self.said("add several", outcome)?;
        let outcome = self
            .asks(
                "Alex Another",
                "admin.competitionPlayers.carryForward",
                "carry-forward-dialog",
            )
            .await;
        self.said("carry forward", outcome)?;
        let outcome = self
            .asks(
                "Pat Fourth",
                "admin.competitionPlayers.remove",
                "remove-player-asks",
            )
            .await;
        self.said("remove asks", outcome)?;
        let outcome = self
            .asks(
                "Pat Fourth",
                "admin.competitionPlayers.withdraw",
                "withdraw-player-asks",
            )
            .await;
        self.said("withdraw asks", outcome)?;
        let outcome = self.block_a_scores().await;
        self.said("block A scores", outcome)?;
        let outcome = self.edit_score().await;
        self.said("edit score", outcome)?;
        let outcome = self.knockout().await;
        self.said("knockout", outcome)?;
        let outcome = self.public().await;
        self.said("public", outcome)?;
        let outcome = self.withdraw_and_archive_a_score().await;
        self.said("withdraw and archive a score", outcome)?;
        let outcome = self.withdrawn_player().await;
        self.said("withdrawn player", outcome)?;
        let outcome = self.archive_asks().await;
        self.said("archive asks", outcome)?;
        let outcome = self.managers().await;
        self.said("managers", outcome)?;
        let outcome = self.scorers().await;
        self.said("scorers", outcome)?;
        let outcome = self.scorers_view(STANDARD, SPRING_OPEN).await;
        self.said("scorer's view", outcome)?;
        let outcome = self.list().await;
        self.said("list", outcome)?;
        let outcome = self.edit_tournament(STANDARD).await;
        self.said("edit tournament", outcome)
    }
}

const SPRING_OPEN_NOTES: [(&str, &str); 2] = [
    (
        "Saturday's order of play",
        "Play starts at **9:00** on all lawns.\n\n- Block A on lawns 1 and 2\n- Block B on lawns 3 \
         and 4\n\nLunch is at 12:30.",
    ),
    (
        "Format",
        "Two blocks of four play a round each. The top two go through to the Final Stage; the rest \
         play the Plate.",
    ),
];

const TRANS_TASMAN_NOTES: [(&str, &str); 1] = [(
    "Order of play, day one",
    "**AUS v NZ** on lawns 1 to 3 from 9:00.\n\n**NZ v ENG** on lawns 4 to 6 from 9:00.\n\nLunch \
     is at 12:30.",
)];
