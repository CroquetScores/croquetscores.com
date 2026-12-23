//! The walk through the guide for tournament managers, in `help_screenshots/walk.rs`: the
//! "Trans-Tasman Tests", played by teams: the teams, their players, the tests and their scores.

use super::super::pictures::TEAMS;
use playwright_rs::protocol::AriaRole;

use super::{
    DIALOG, PANEL, SHORT, Step, TALL, TEAMS_MANAGER, TRANS_TASMAN, TRANS_TASMAN_NOTES, Target,
    Walk, named, new_context, settle, sign_in,
};

impl Walk {
    // The Trans-Tasman Tests, created by an account of its own in a window of its own.
    pub(super) async fn teams(&mut self) -> Step {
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

    pub(super) async fn tests(&mut self) -> Step {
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
