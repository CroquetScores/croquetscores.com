//! The walk through the guide for tournament managers, in `help_screenshots/walk.rs`: the
//! "Spring Open" as the public sees it, and a score withdrawn and archived.

use super::super::pictures::STANDARD;
use playwright_rs::protocol::AriaRole;

use super::{DIALOG, SHORT, SPRING_OPEN, Step, Walk, containing, named, settle};

impl Walk {
    // What the public sees.
    pub(super) async fn public(&mut self) -> Step {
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

    pub(super) async fn withdraw_and_archive_a_score(&mut self) -> Step {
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

    pub(super) async fn withdrawn_player(&mut self) -> Step {
        Self::click(&self.tab("admin.competitionView.players")).await?;
        Self::click(&self.row_button("Pat Fourth", "admin.competitionPlayers.withdraw")).await?;
        self.wait_for(DIALOG).await?;
        Self::click(&self.page.locator(format!("{DIALOG} button.button-submit"))).await?;
        settle().await;
        self.shoot(STANDARD, "competition-players-withdrawn", self.panel())
            .await
    }

    // A player in a competition with no game yet, who is asked about.
    pub(super) async fn archive_asks(&mut self) -> Step {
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
}
