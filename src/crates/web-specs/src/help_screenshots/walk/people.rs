//! The walk through the guide for tournament managers, in `help_screenshots/walk.rs`: the managers
//! and scorers, what a scorer sees, the list of tournaments, and the manager notes.

use super::super::pictures::STANDARD;
use playwright_rs::BrowserContext;
use playwright_rs::protocol::AriaRole;

use super::{
    DIALOG, PANEL, SHORT, SPRING_OPEN, Step, TALL, Target, Walk, named, new_context, settle,
    sign_in,
};

impl Walk {
    async fn panel_input(&self, value: &str) -> Step {
        self.page
            .locator(format!("{PANEL} input"))
            .first()
            .fill(value, None)
            .await?;
        Ok(())
    }

    pub(super) async fn add_person(&self, tab: &str, add: &str, email_address: &str) -> Step {
        Self::click(&self.tab(tab)).await?;
        self.panel_input(email_address).await?;
        Self::click(&self.button(add)).await?;
        settle().await;
        Ok(())
    }

    pub(super) async fn managers(&mut self) -> Step {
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

    pub(super) async fn scorers(&mut self) -> Step {
        self.add_person(
            "admin.view.scorers",
            "admin.scorers.add",
            "chris@example.com",
        )
        .await?;
        self.shoot(STANDARD, "scorers-tab", self.panel()).await
    }

    // The tournament as the scorer added to it sees it, in a window of their own.
    pub(super) async fn scorers_view(&mut self, kind: &'static str, tournament: &str) -> Step {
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
    pub(super) async fn list(&mut self) -> Step {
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

    pub(super) async fn edit_tournament(&mut self, kind: &'static str) -> Step {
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
    pub(super) async fn notes(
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
}
