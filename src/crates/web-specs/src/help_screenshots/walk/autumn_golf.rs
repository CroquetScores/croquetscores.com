//! The walk through the guide for tournament managers, in `help_screenshots/walk.rs`: the "Autumn
//! Golf", a golf croquet tournament with a block played as Advantage Golf Croquet, for the dialog
//! that asks for hoops and targets in place of scores.

use super::super::pictures::STANDARD;

use super::{ADVANTAGE_MANAGER, DIALOG, PANEL, Step, Walk, new_context, settle, sign_in};

const AUTUMN_GOLF: &str = "/admin/2026/gc/autumn-golf";

impl Walk {
    // Created by an account of its own in a window of its own, as the Trans-Tasman Tests are, so
    // that the lists of tournaments in the other pictures hold only what they did.
    pub(super) async fn advantage(&mut self) -> Step {
        if !self.pictures.wanted(STANDARD, "add-advantage-score-dialog") {
            return Ok(());
        }
        let context = new_context(&self.browser, &self.base_url, self.tag).await?;
        self.page = context.new_page().await?;
        let walked = self.advantage_in_its_window().await;
        let _ = context.close().await;
        self.said("advantage score", walked)
    }

    async fn advantage_in_its_window(&mut self) -> Step {
        sign_in(&self.page, &self.base_url, ADVANTAGE_MANAGER).await?;
        self.goto("/admin/tournaments/new").await?;
        self.wait_for("#field-name").await?;
        self.fill("#field-name", "Autumn Golf").await?;
        self.fill("#field-starts", "2026-10-31").await?;
        self.fill("#field-finishes", "2026-10-31").await?;
        self.choose_value("#field-sport", "gc").await?;
        self.choose_value("#field-country", "au").await?;
        Self::click(&self.button("admin.newTournament.submit")).await?;
        self.wait_for_url(&format!("**{AUTUMN_GOLF}**")).await?;
        // Where this language's was put, since the languages of one run share a site, and the
        // second to be called Autumn Golf is given an address of its own.
        let created = self.page.url();
        let address = created
            .strip_prefix(&self.base_url)
            .and_then(|path| path.split(['?', '#']).next())
            .unwrap_or(AUTUMN_GOLF)
            .to_owned();

        Self::click(&self.tab("admin.view.players")).await?;
        Self::click(&self.button("admin.players.add")).await?;
        self.wait_for(DIALOG).await?;
        for name in ["Sam Someone", "Alex Another"] {
            self.fill(&format!("{DIALOG} #field-name"), name).await?;
            Self::click(&self.in_dialog("admin.player.add")).await?;
            settle().await;
        }
        self.close_dialog().await?;

        Self::click(&self.tab("admin.view.competitions")).await?;
        Self::click(&self.button("admin.competitions.add")).await?;
        self.wait_for(DIALOG).await?;
        self.fill(&format!("{DIALOG} #field-name"), "Block A")
            .await?;
        self.page
            .locator(format!("{DIALOG} #field-advantage"))
            .check(None)
            .await?;
        Self::click(&self.in_dialog("admin.competition.add")).await?;
        settle().await;
        self.close_dialog().await?;

        self.open_in(&address, "Block A").await?;
        Self::click(&self.tab("admin.competitionView.players")).await?;
        self.wait_for(&format!("{PANEL} select")).await?;
        self.enter(&["Sam Someone", "Alex Another"]).await?;
        Self::click(&self.tab("admin.competitionView.scores")).await?;
        Self::click(&self.button("admin.scores.add")).await?;
        self.wait_for(DIALOG).await?;
        self.choose_label(&format!("{DIALOG} #field-winner"), "Sam Someone")
            .await?;
        self.choose_label(&format!("{DIALOG} #field-loser"), "Alex Another")
            .await?;
        // The guide's own example: as many hoops each, won by the player with the lower target.
        for (field, typed) in [
            ("winnerHoops", "5"),
            ("winnerTarget", "6"),
            ("loserHoops", "5"),
            ("loserTarget", "8"),
        ] {
            self.fill(&format!("{DIALOG} #field-{field}"), typed)
                .await?;
        }
        self.shoot(STANDARD, "add-advantage-score-dialog", self.dialog())
            .await
    }
}
