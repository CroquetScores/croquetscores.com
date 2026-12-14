//! The walk through the guide for tournament managers, in one language, taking each picture at
//! the moment the guide describes it: the "Spring Open", played by single players, and then the
//! "Trans-Tasman Tests", played by teams, each created through the admin's own forms and dialogs
//! as a manager creates one. The port of the walk in `scripts/help-screenshots.mjs`, with its
//! example names and scores, which are the same in every language so that a picture in one can be
//! held beside another's.
//!
//! Fields are found by the ids the forms give them, which are the same in every language, and
//! buttons and tabs by what the language says on them ([`Words`]).
use std::path::Path;
use std::time::Duration;

use playwright_rs::protocol::{
    AriaRole, BrowserContextOptions, Cookie, FilterOptions, GetByRoleOptions, Locator, Page,
    Viewport,
};
use playwright_rs::{Browser, BrowserContext, ScreenshotOptions, SelectOption, WaitUntil};

use super::pictures::{Pictures, STANDARD, TEAMS};
use super::words::Words;

/// The password every account of the walk is given.
pub const PASSWORD: &str = "correct horse battery staple";

/// The manager who creates the Spring Open.
pub const MANAGER: &str = "manager@example.com";

/// The manager who creates the Trans-Tasman Tests, an account of its own so that the admin's list
/// holds only it, as the guide's picture of the list does.
pub const TEAMS_MANAGER: &str = "teams@example.com";

/// Every account the walk signs in as or names, and what each is called.
pub const ACCOUNTS: [(&str, &str); 4] = [
    (MANAGER, "Sam Someone"),
    ("alex@example.com", "Alex Another"),
    ("chris@example.com", "Chris Third"),
    (TEAMS_MANAGER, "Terry Teams"),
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
    /// The language's folder of `docs/help`.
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
/// in and creating the Spring Open with its players and competitions, stops the walk, as it stops
/// the TypeScript script's.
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
/// did not.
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
                const style = document.createElement("style");
                style.textContent = ':root {{ --font-body: "Ubuntu Sans", {script_font}, system-ui, sans-serif; }}';
                document.head.append(style);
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

    // The new tournament form, filled in, and then created.
    async fn new_spring_open(&mut self) -> Step {
        self.goto("/admin/tournaments/new").await?;
        self.wait_for("#field-name").await?;
        self.fill("#field-name", "Spring Open").await?;
        self.fill("#field-starts", "2026-10-17").await?;
        self.fill("#field-finishes", "2026-10-18").await?;
        self.choose_value("#field-country", "au").await?;
        self.choose_value("#field-region", "vic").await?;
        self.fill(
            "#field-subtitle",
            "Lawns open from 8:30. Lunch is at 12:30 each day.",
        )
        .await?;
        self.whole_page(STANDARD, "new-tournament").await?;
        Self::click(&self.button("admin.newTournament.submit")).await?;
        self.wait_for_url(&format!("**{SPRING_OPEN}**")).await
    }

    async fn players(&mut self) -> Step {
        Self::click(&self.tab("admin.view.players")).await?;
        Self::click(&self.button("admin.players.add")).await?;
        self.wait_for(DIALOG).await?;
        let mut first = true;
        for (name, representing, flag) in [
            ("Sam Someone", "Canterbury Croquet Club", "nz"),
            ("Alex Another", "Melbourne", "au"),
            ("Chris Third", "Sydney", "au"),
            ("Pat Fourth", "Wellington", "nz"),
            ("Jo Fifth", "Cheltenham", "england"),
            ("Kim Sixth", "Dunedin", ""),
            ("Lee Mistake", "", ""),
        ] {
            self.fill(&format!("{DIALOG} #field-name"), name).await?;
            self.fill(&format!("{DIALOG} #field-representing"), representing)
                .await?;
            if !flag.is_empty() {
                self.choose_value(&format!("{DIALOG} #field-flag"), flag)
                    .await?;
            }
            if first {
                self.shoot(STANDARD, "add-player-dialog", self.dialog())
                    .await?;
            }
            Self::click(&self.in_dialog("admin.player.add")).await?;
            settle().await;
            if first {
                self.shoot(STANDARD, "add-player-dialog-added", self.dialog())
                    .await?;
            }
            first = false;
        }
        self.close_dialog().await
    }

    // The Players tab with one archived.
    async fn archive_lee(&mut self) -> Step {
        Self::click(&self.row_button("Lee Mistake", "admin.players.archive")).await?;
        settle().await;
        self.shoot(STANDARD, "players-tab", self.panel()).await
    }

    // The Add Pair dialog, with two players chosen and then cancelled, so that the tournament
    // goes on with the players it has.
    async fn add_pair(&mut self) -> Step {
        Self::click(&self.button("admin.players.addPair")).await?;
        self.wait_for(DIALOG).await?;
        self.choose_label(&format!("{DIALOG} #field-first"), "Sam Someone")
            .await?;
        self.choose_label(&format!("{DIALOG} #field-second"), "Alex Another")
            .await?;
        self.shoot(STANDARD, "add-pair-dialog", self.dialog())
            .await?;
        self.close_dialog().await
    }

    async fn edit_player(&mut self) -> Step {
        Self::click(&self.row_button("Sam Someone", "admin.players.edit")).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, "edit-player-dialog", self.dialog())
            .await?;
        self.close_dialog().await
    }

    async fn competitions(&mut self) -> Step {
        Self::click(&self.tab("admin.view.competitions")).await?;
        Self::click(&self.button("admin.competitions.add")).await?;
        self.wait_for(DIALOG).await?;
        let mut shown: Vec<&str> = Vec::new();
        for (name, kind, places) in [
            ("Block A", "block", None),
            ("Block B", "block", None),
            ("Final Stage", "knockout", Some("4")),
            ("Plate", "swiss", None),
            ("Consolation", "block", None),
        ] {
            let first_of_kind = !shown.contains(&kind);
            shown.push(kind);
            let outcome = self
                .add_competition(name, kind, places, first_of_kind)
                .await;
            self.said(&format!("add {name}"), outcome)?;
        }
        self.close_dialog().await
    }

    async fn add_competition(
        &mut self,
        name: &str,
        kind: &str,
        places: Option<&str>,
        first_of_kind: bool,
    ) -> Step {
        self.fill(&format!("{DIALOG} #field-name"), name).await?;
        self.page
            .locator(format!("{DIALOG} #field-kind-{kind}"))
            .check(None)
            .await?;
        // A block's picture keeps the 1 the dialog begins on, as the guide describes it, rather
        // than a changed value.
        if kind != "knockout" {
            self.fill(
                &format!("{DIALOG} #field-best-of"),
                if kind == "block" { "1" } else { "3" },
            )
            .await?;
        }
        if let Some(places) = places {
            self.choose_value(&format!("{DIALOG} #field-places"), places)
                .await?;
        }
        if first_of_kind {
            let picture = match kind {
                "block" => "add-competition-block",
                "knockout" => "add-competition-knockout",
                _ => "add-competition-swiss",
            };
            self.shoot(STANDARD, picture, self.dialog()).await?;
        }
        Self::click(&self.in_dialog("admin.competition.add")).await?;
        settle().await;
        Ok(())
    }

    async fn archive_consolation(&mut self) -> Step {
        Self::click(&self.row_button("Consolation", "admin.competitions.archive")).await?;
        settle().await;
        self.shoot(STANDARD, "competitions-tab", self.panel()).await
    }

    // A competition's page, reached by its name on the Competitions tab.
    async fn open(&self, name: &str) -> Step {
        self.goto(SPRING_OPEN).await?;
        Self::click(&self.tab("admin.view.competitions")).await?;
        Self::click(
            &self
                .page
                .get_by_role(AriaRole::Link, Some(named(name)))
                .first(),
        )
        .await?;
        self.wait_for_url("**/competitions/**").await?;
        settle().await;
        Ok(())
    }

    async fn enter(&self, names: &[&str]) -> Step {
        for name in names {
            let label = if *name == "Bye" {
                self.words.say("admin.competitionPlayers.bye")
            } else {
                (*name).to_owned()
            };
            self.page
                .locator(format!("{PANEL} select"))
                .first()
                .select_option(SelectOption::Label(label), None)
                .await?;
            Self::click(&self.button("admin.competitionPlayers.add")).await?;
            settle().await;
        }
        Ok(())
    }

    async fn add_game(
        &mut self,
        (winner, winner_score, loser, loser_score): (&str, &str, &str, &str),
        first: bool,
    ) -> Step {
        Self::click(&self.button("admin.scores.add")).await?;
        self.wait_for(DIALOG).await?;
        self.choose_label(&format!("{DIALOG} #field-winner"), winner)
            .await?;
        self.fill(&format!("{DIALOG} #field-winnerScore"), winner_score)
            .await?;
        self.choose_label(&format!("{DIALOG} #field-loser"), loser)
            .await?;
        self.fill(&format!("{DIALOG} #field-loserScore"), loser_score)
            .await?;
        if first {
            self.shoot(STANDARD, "add-score-dialog", self.dialog())
                .await?;
        }
        Self::click(&self.in_dialog("admin.score.add")).await?;
        settle().await;
        if first {
            self.shoot(STANDARD, "add-score-dialog-added", self.dialog())
                .await?;
        }
        self.close_dialog().await
    }

    async fn block_a_players(&mut self) -> Step {
        self.open("Block A").await?;
        Self::click(&self.tab("admin.competitionView.players")).await?;
        self.enter(&["Sam Someone", "Alex Another", "Chris Third", "Pat Fourth"])
            .await?;
        self.shoot(STANDARD, "competition-players-tab", self.panel())
            .await
    }

    // Two of the three players still to be chosen are ticked, and the dialog cancelled, so that
    // Block A goes on with the four it has.
    async fn add_several(&mut self) -> Step {
        Self::click(&self.button("admin.competitionPlayers.addSeveral")).await?;
        self.wait_for(DIALOG).await?;
        for name in ["Jo Fifth", "Kim Sixth"] {
            self.page
                .locator(DIALOG)
                .get_by_label(name, true)
                .check(None)
                .await?;
        }
        self.shoot(STANDARD, "add-players-dialog", self.dialog())
            .await?;
        self.close_dialog().await
    }

    // A dialog that a player's button opens, photographed and closed.
    async fn asks(&mut self, player: &str, key: &str, picture: &'static str) -> Step {
        Self::click(&self.row_button(player, key)).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, picture, self.dialog()).await?;
        self.close_dialog().await
    }

    async fn block_a_scores(&mut self) -> Step {
        Self::click(&self.tab("admin.competitionView.scores")).await?;
        self.add_game(("Sam Someone", "26tp", "Alex Another", "17"), true)
            .await?;
        for game in [
            ("Alex Another", "26", "Sam Someone", "12"),
            ("Chris Third", "26", "Pat Fourth", "23"),
            ("Pat Fourth", "26", "Sam Someone", "20"),
            ("Chris Third", "26", "Alex Another", "25"),
        ] {
            self.add_game(game, false).await?;
        }
        Ok(())
    }

    async fn edit_score(&mut self) -> Step {
        Self::click(&self.button("admin.scores.edit").first()).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, "edit-score-dialog", self.dialog())
            .await?;
        self.close_dialog().await
    }

    async fn knockout(&mut self) -> Step {
        self.open("Final Stage").await?;
        Self::click(&self.tab("admin.competitionView.players")).await?;
        self.enter(&["Sam Someone", "Chris Third", "Pat Fourth"])
            .await?;
        Self::click(&self.tab("admin.competitionView.scores")).await?;
        Self::click(&self.button("admin.scores.add")).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, "draw-not-filled", self.dialog())
            .await?;
        self.close_dialog().await?;
        Self::click(&self.tab("admin.competitionView.players")).await?;
        self.enter(&["Bye"]).await?;
        self.shoot(STANDARD, "knockout-players", self.panel())
            .await?;
        Self::click(&self.tab("admin.competitionView.scores")).await?;
        self.add_game(("Sam Someone", "26", "Chris Third", "9"), false)
            .await?;
        Self::click(&self.tab("admin.competitionView.players")).await?;
        self.wait_for(&format!("{PANEL} li, {PANEL} tr")).await?;
        settle().await;
        self.shoot(STANDARD, "knockout-players-fixed", self.panel())
            .await
    }

    // What the public sees.
    async fn public(&mut self) -> Step {
        self.set_viewport(SHORT).await?;
        self.goto("/2026/ac/spring-open").await?;
        self.whole_page(STANDARD, "public-tournament").await?;
        Self::click(
            &self
                .page
                .get_by_role(AriaRole::Link, Some(named("Block A")))
                .first(),
        )
        .await?;
        settle().await;
        self.shoot(STANDARD, "public-block-grid", self.window())
            .await?;
        // By where it leads, as the teams' test is below, since its words are the public pages'
        // and not among the admin's that the language's words are read from.
        Self::click(&self.page.locator(r#"a[href$="/summary"]"#).first()).await?;
        settle().await;
        self.shoot(STANDARD, "public-block-summary", self.window())
            .await?;
        self.goto("/2026/ac/spring-open").await?;
        Self::click(
            &self
                .page
                .get_by_role(AriaRole::Link, Some(named("Final Stage")))
                .first(),
        )
        .await?;
        settle().await;
        self.shoot(STANDARD, "public-knockout", self.window())
            .await?;
        self.goto("/2026/ac/spring-open/notes").await?;
        self.shoot(STANDARD, "public-notes", self.window()).await
    }

    async fn withdraw_and_archive_a_score(&mut self) -> Step {
        self.open("Block A").await?;
        Self::click(&self.tab("admin.competitionView.scores")).await?;
        settle().await;
        let score_row = |parts: &[&str]| {
            parts
                .iter()
                .fold(self.page.locator("li, tr, .row"), |rows, part| {
                    rows.filter(containing(part))
                })
                .last()
        };
        Self::click(&score_row(&["Pat Fourth", "Sam Someone"]).get_by_role(
            AriaRole::Button,
            Some(named(&self.words.say("admin.scores.withdraw"))),
        ))
        .await?;
        settle().await;
        Self::click(&score_row(&["Alex Another", "25"]).get_by_role(
            AriaRole::Button,
            Some(named(&self.words.say("admin.scores.archive"))),
        ))
        .await?;
        settle().await;
        self.shoot(STANDARD, "scores-tab", self.panel()).await
    }

    async fn withdrawn_player(&mut self) -> Step {
        Self::click(&self.tab("admin.competitionView.players")).await?;
        Self::click(&self.row_button("Pat Fourth", "admin.competitionPlayers.withdraw")).await?;
        self.wait_for(DIALOG).await?;
        Self::click(&self.page.locator(format!("{DIALOG} button.button-submit"))).await?;
        settle().await;
        self.shoot(STANDARD, "competition-players-withdrawn", self.panel())
            .await
    }

    // A player in a competition with no game yet, who is asked about.
    async fn archive_asks(&mut self) -> Step {
        self.open("Block B").await?;
        Self::click(&self.tab("admin.competitionView.players")).await?;
        self.enter(&["Jo Fifth"]).await?;
        self.goto(SPRING_OPEN).await?;
        Self::click(&self.tab("admin.view.players")).await?;
        Self::click(&self.row_button("Jo Fifth", "admin.players.archive")).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, "archive-player-asks", self.dialog())
            .await?;
        self.close_dialog().await
    }

    async fn panel_input(&self, value: &str) -> Step {
        self.page
            .locator(format!("{PANEL} input"))
            .first()
            .fill(value, None)
            .await?;
        Ok(())
    }

    async fn add_person(&self, tab: &str, add: &str, email_address: &str) -> Step {
        Self::click(&self.tab(tab)).await?;
        self.panel_input(email_address).await?;
        Self::click(&self.button(add)).await?;
        settle().await;
        Ok(())
    }

    async fn managers(&mut self) -> Step {
        self.goto(SPRING_OPEN).await?;
        self.add_person(
            "admin.view.managers",
            "admin.managers.add",
            "alex@example.com",
        )
        .await?;
        self.shoot(STANDARD, "managers-tab", self.panel()).await?;
        self.panel_input("nobody@example.com").await?;
        Self::click(&self.button("admin.managers.add")).await?;
        settle().await;
        self.shoot(STANDARD, "managers-tab-refused", self.panel())
            .await?;
        self.panel_input("").await?;
        Self::click(&self.row_button("Alex Another", "admin.people.remove")).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, "remove-manager-asks", self.dialog())
            .await?;
        self.close_dialog().await
    }

    async fn scorers(&mut self) -> Step {
        self.add_person(
            "admin.view.scorers",
            "admin.scorers.add",
            "chris@example.com",
        )
        .await?;
        self.shoot(STANDARD, "scorers-tab", self.panel()).await
    }

    // The tournament as the scorer added to it sees it, in a window of their own.
    async fn scorers_view(&mut self, kind: &'static str, tournament: &str) -> Step {
        if !self.pictures.wanted(kind, "scorer-tournament-page") {
            return Ok(());
        }
        let scorer = new_context(&self.browser, &self.base_url, self.tag).await?;
        let seen = self.scorer_sees(&scorer, kind, tournament).await;
        let _ = scorer.close().await;
        seen
    }

    async fn scorer_sees(
        &mut self,
        scorer: &BrowserContext,
        kind: &'static str,
        tournament: &str,
    ) -> Step {
        let other = scorer.new_page().await?;
        sign_in(&other, &self.base_url, "chris@example.com").await?;
        other
            .goto(&format!("{}{tournament}", self.base_url), None)
            .await?;
        let panel = other.locator(PANEL).first();
        panel.wait_for(None).await?;
        self.shoot(kind, "scorer-tournament-page", Target::Element(panel))
            .await
    }

    // The list, and changing and archiving.
    async fn list(&mut self) -> Step {
        self.set_viewport(SHORT).await?;
        self.goto("/admin").await?;
        self.wait_for(PANEL).await?;
        self.shoot(STANDARD, "admin-list", self.window()).await?;
        Self::click(&self.button("admin.tournaments.archive").first()).await?;
        settle().await;
        self.shoot(STANDARD, "admin-list-archived", self.panel())
            .await?;
        Self::click(&self.button("admin.tournaments.restore").first()).await?;
        settle().await;
        Ok(())
    }

    async fn edit_tournament(&mut self, kind: &'static str) -> Step {
        self.set_viewport(TALL).await?;
        let edit = "admin.tournaments.edit";
        let link = self
            .page
            .get_by_role(AriaRole::Link, Some(named(&self.words.say(edit))));
        Self::click(&link.or_(&self.button(edit)).first()).await?;
        self.wait_for("#field-name").await?;
        settle().await;
        self.whole_page(kind, "edit-tournament").await
    }

    // The notes of a tournament: the first written, previewed and added, the rest added, and
    // deleting one asked about.
    async fn notes(
        &mut self,
        kind: &'static str,
        tournament: &str,
        notes: &[(&str, &str)],
    ) -> Step {
        self.goto(tournament).await?;
        Self::click(&self.tab("admin.view.notes")).await?;
        let mut first = true;
        for (title, description) in notes {
            Self::click(&self.button("admin.notes.add")).await?;
            self.fill("#field-title", title).await?;
            self.page
                .locator(format!("{PANEL} textarea"))
                .first()
                .fill(description, None)
                .await?;
            if first {
                self.shoot(kind, "note-panel", self.panel()).await?;
                Self::click(&self.tab_or_button("admin.note.preview")).await?;
                settle().await;
                self.shoot(kind, "note-preview", self.panel()).await?;
                Self::click(&self.tab_or_button("admin.note.write")).await?;
            }
            Self::click(&self.button("admin.note.add")).await?;
            settle().await;
            first = false;
        }
        self.shoot(kind, "notes-tab", self.panel()).await?;
        Self::click(&self.button("admin.notes.delete").first()).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(kind, "delete-note-asks", self.dialog()).await?;
        self.close_dialog().await
    }

    // The Trans-Tasman Tests, created by an account of its own in a window of its own.

    async fn teams(&mut self) -> Step {
        let context = new_context(&self.browser, &self.base_url, self.tag).await?;
        self.page = context.new_page().await?;
        let walked = self.teams_in_their_window().await;
        let _ = context.close().await;
        walked
    }

    async fn teams_in_their_window(&mut self) -> Step {
        sign_in(&self.page, &self.base_url, TEAMS_MANAGER).await?;
        let outcome = self.new_trans_tasman().await;
        self.said("teams tournament", outcome)?;
        let outcome = self.two_teams_needed().await;
        self.said("two teams needed", outcome)?;
        let outcome = self.add_teams().await;
        self.said("teams", outcome)?;
        let outcome = self.team_players().await;
        self.said("team players", outcome)?;
        let outcome = self.tests().await;
        self.said("tests", outcome)?;
        let outcome = self.test_scores().await;
        self.said("test scores", outcome)?;
        let outcome = self.notes(TEAMS, TRANS_TASMAN, &TRANS_TASMAN_NOTES).await;
        self.said("teams notes", outcome)?;
        let outcome = self.teams_managers().await;
        self.said("teams managers", outcome)?;
        let outcome = self.scorers_view(TEAMS, TRANS_TASMAN).await;
        self.said("teams scorer's view", outcome)?;
        let outcome = self.teams_list().await;
        self.said("teams list", outcome)?;
        let outcome = self.edit_tournament(TEAMS).await;
        self.said("teams edit", outcome)?;
        let outcome = self.teams_public().await;
        self.said("teams public", outcome)
    }

    async fn new_trans_tasman(&mut self) -> Step {
        self.goto("/admin/tournaments/new").await?;
        self.wait_for("#field-name").await?;
        self.fill("#field-name", "Trans-Tasman Tests").await?;
        self.fill("#field-starts", "2026-10-24").await?;
        self.fill("#field-finishes", "2026-10-25").await?;
        self.choose_value("#field-format", "Teams").await?;
        self.choose_value("#field-country", "au").await?;
        self.whole_page(TEAMS, "new-tournament").await?;
        Self::click(&self.button("admin.newTournament.submit")).await?;
        self.wait_for_url(&format!("**{TRANS_TASMAN}**")).await?;
        settle().await;
        self.set_viewport(SHORT).await?;
        self.shoot(TEAMS, "tournament-page-empty", self.window())
            .await?;
        self.set_viewport(TALL).await
    }

    async fn two_teams_needed(&mut self) -> Step {
        Self::click(&self.tab("admin.view.tests")).await?;
        settle().await;
        self.shoot(TEAMS, "tests-tab-two-teams-needed", self.panel())
            .await?;
        Self::click(&self.tab("admin.view.teams")).await
    }

    async fn add_teams(&mut self) -> Step {
        Self::click(&self.button("admin.teams.add")).await?;
        self.wait_for(DIALOG).await?;
        let mut first = true;
        for (name, short, flag) in [
            ("Australia", "AUS", "au"),
            ("New Zealand", "NZ", "nz"),
            ("England", "ENG", "england"),
            ("Wales", "WAL", "wales"),
        ] {
            self.fill(&format!("{DIALOG} #field-name"), name).await?;
            self.fill(&format!("{DIALOG} #field-short-name"), short)
                .await?;
            self.choose_value(&format!("{DIALOG} #field-flag"), flag)
                .await?;
            if first {
                self.shoot(TEAMS, "add-team-dialog", self.dialog()).await?;
            }
            Self::click(&self.in_dialog("admin.team.add")).await?;
            settle().await;
            if first {
                self.shoot(TEAMS, "add-team-dialog-added", self.dialog())
                    .await?;
            }
            first = false;
        }
        self.close_dialog().await?;
        Self::click(&self.row_button("Australia", "admin.teams.edit")).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(TEAMS, "edit-team-dialog", self.dialog()).await?;
        self.close_dialog().await?;
        Self::click(&self.row_button("Wales", "admin.teams.archive")).await?;
        settle().await;
        self.shoot(TEAMS, "teams-tab", self.panel()).await
    }

    async fn team_players(&mut self) -> Step {
        let mut first = true;
        for (team, names) in [
            (
                "Australia",
                &["Pat Player", "Pam Partner", "Perry Plumb", "Spare Person"][..],
            ),
            (
                "New Zealand",
                &["Kim Keeper", "Ken Kicker", "Kerry Kiwi"][..],
            ),
        ] {
            self.goto(TRANS_TASMAN).await?;
            Self::click(&self.tab("admin.view.teams")).await?;
            Self::click(
                &self
                    .page
                    .get_by_role(AriaRole::Link, Some(named(team)))
                    .first(),
            )
            .await?;
            self.wait_for_url("**/teams/**").await?;
            settle().await;
            Self::click(&self.button("admin.players.add")).await?;
            self.wait_for(DIALOG).await?;
            for name in names {
                self.fill(&format!("{DIALOG} #field-name"), name).await?;
                if first {
                    self.shoot(TEAMS, "add-team-player-dialog", self.dialog())
                        .await?;
                    first = false;
                }
                Self::click(&self.in_dialog("admin.player.add")).await?;
                settle().await;
            }
            self.close_dialog().await?;
            if team == "Australia" {
                Self::click(&self.row_button("Spare Person", "admin.players.archive")).await?;
                settle().await;
                self.whole_page(TEAMS, "team-page").await?;
            }
        }
        Ok(())
    }

    async fn tests(&mut self) -> Step {
        self.goto(TRANS_TASMAN).await?;
        Self::click(&self.tab("admin.view.tests")).await?;
        Self::click(&self.button("admin.tests.add")).await?;
        self.wait_for(DIALOG).await?;
        let mut first = true;
        for (one, other) in [
            ("Australia", "New Zealand"),
            ("New Zealand", "England"),
            ("Australia", "England"),
        ] {
            self.choose_label(&format!("{DIALOG} #field-firstTeam"), one)
                .await?;
            self.choose_label(&format!("{DIALOG} #field-secondTeam"), other)
                .await?;
            self.fill(&format!("{DIALOG} #field-starts"), "2026-10-24")
                .await?;
            self.fill(&format!("{DIALOG} #field-finishes"), "2026-10-25")
                .await?;
            self.fill(&format!("{DIALOG} #field-expectedMatches"), "6")
                .await?;
            self.fill(&format!("{DIALOG} #field-bestOf"), "3").await?;
            self.fill(&format!("{DIALOG} #field-group"), "Block A")
                .await?;
            if first {
                self.shoot(TEAMS, "add-test-dialog", self.dialog()).await?;
            }
            Self::click(&self.in_dialog("admin.test.add")).await?;
            settle().await;
            if first {
                self.shoot(TEAMS, "add-test-dialog-added", self.dialog())
                    .await?;
            }
            first = false;
        }
        self.close_dialog().await?;
        Self::click(&self.row_button("AUS", "admin.tests.edit").first()).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(TEAMS, "edit-test-dialog", self.dialog()).await?;
        self.close_dialog().await?;
        self.shoot(TEAMS, "tests-tab", self.panel()).await?;
        self.whole_page(TEAMS, "tournament-page").await
    }

    async fn test_scores(&mut self) -> Step {
        Self::click(&self.page.locator(r"role=link[name=/AUS\s*v\s*NZ/]").first()).await?;
        self.wait_for_url("**/tests/**").await?;
        settle().await;
        let mut first = true;
        for (winner, winner_score, loser, loser_score) in [
            ("Pat Player", "26tp", "Kim Keeper", "14"),
            ("Kim Keeper", "26", "Pat Player", "3"),
            ("Pat Player", "17", "Kim Keeper", "16"),
            ("Ken Kicker", "26", "Pam Partner", "11"),
            ("Perry Plumb", "26", "Kerry Kiwi", "25"),
            ("Perry Plumb", "26", "Kerry Kiwi", "0"),
        ] {
            Self::click(&self.button("admin.scores.add")).await?;
            self.wait_for(DIALOG).await?;
            self.choose_label(&format!("{DIALOG} #field-winner"), winner)
                .await?;
            self.fill(&format!("{DIALOG} #field-winnerScore"), winner_score)
                .await?;
            self.choose_label(&format!("{DIALOG} #field-loser"), loser)
                .await?;
            self.fill(&format!("{DIALOG} #field-loserScore"), loser_score)
                .await?;
            if first {
                self.shoot(TEAMS, "add-test-score-dialog", self.dialog())
                    .await?;
            }
            Self::click(&self.in_dialog("admin.score.add")).await?;
            settle().await;
            first = false;
            self.close_dialog().await?;
        }
        self.shoot(TEAMS, "test-page-panel", self.panel()).await
    }

    async fn teams_managers(&mut self) -> Step {
        self.goto(TRANS_TASMAN).await?;
        self.add_person(
            "admin.view.managers",
            "admin.managers.add",
            "alex@example.com",
        )
        .await?;
        self.shoot(TEAMS, "managers-tab", self.panel()).await?;
        Self::click(&self.row_button("Alex Another", "admin.people.remove")).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(TEAMS, "remove-manager-asks", self.dialog())
            .await?;
        self.close_dialog().await?;
        self.add_person(
            "admin.view.scorers",
            "admin.scorers.add",
            "chris@example.com",
        )
        .await?;
        self.shoot(TEAMS, "scorers-tab", self.panel()).await
    }

    async fn teams_list(&mut self) -> Step {
        self.set_viewport(SHORT).await?;
        self.goto("/admin").await?;
        self.wait_for(PANEL).await?;
        self.shoot(TEAMS, "admin-list", self.window()).await
    }

    async fn teams_public(&mut self) -> Step {
        self.set_viewport(SHORT).await?;
        let whole = Target::Whole(self.page.clone());
        self.goto("/2026/ac/trans-tasman-tests").await?;
        self.shoot(TEAMS, "public-tournament", whole).await?;
        self.goto("/2026/ac/trans-tasman-tests/players").await?;
        self.shoot(TEAMS, "public-players", Target::Whole(self.page.clone()))
            .await?;
        self.goto("/2026/ac/trans-tasman-tests").await?;
        Self::click(
            &self
                .page
                .get_by_role(AriaRole::Link, Some(named("Block A")))
                .first(),
        )
        .await?;
        settle().await;
        self.shoot(TEAMS, "public-group", Target::Whole(self.page.clone()))
            .await?;
        // By where it leads, since what "vs" is called is the language's.
        Self::click(&self.page.locator(r#"a[href*="/tests/"]"#).first()).await?;
        settle().await;
        self.shoot(TEAMS, "public-test", Target::Whole(self.page.clone()))
            .await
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
