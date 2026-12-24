//! The walk through the guide for tournament managers, in `help_screenshots/walk.rs`: the
//! "Spring Open"'s competitions added, its players entered and its games scored.

use super::super::pictures::STANDARD;
use playwright_rs::SelectOption;
use playwright_rs::protocol::AriaRole;

use super::{DIALOG, PANEL, SPRING_OPEN, Step, Walk, named, settle};

impl Walk {
    pub(super) async fn competitions(&mut self) -> Step {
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

    pub(super) async fn archive_consolation(&mut self) -> Step {
        Self::click(&self.row_button("Consolation", "admin.competitions.archive")).await?;
        settle().await;
        self.shoot(STANDARD, "competitions-tab", self.panel()).await
    }

    // A competition's page of the Spring Open.
    pub(super) async fn open(&self, name: &str) -> Step {
        self.open_in(SPRING_OPEN, name).await
    }

    // A competition's page, reached by its name on the Competitions tab of `tournament`.
    pub(super) async fn open_in(&self, tournament: &str, name: &str) -> Step {
        self.goto(tournament).await?;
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

    pub(super) async fn enter(&self, names: &[&str]) -> Step {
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

    pub(super) async fn block_a_players(&mut self) -> Step {
        self.open("Block A").await?;
        Self::click(&self.tab("admin.competitionView.players")).await?;
        self.enter(&["Sam Someone", "Alex Another", "Chris Third", "Pat Fourth"])
            .await?;
        self.shoot(STANDARD, "competition-players-tab", self.panel())
            .await
    }

    // Two of the three players still to be chosen are ticked, and the dialog cancelled, so that
    // Block A goes on with the four it has.
    pub(super) async fn add_several(&mut self) -> Step {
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
    pub(super) async fn asks(&mut self, player: &str, key: &str, picture: &'static str) -> Step {
        Self::click(&self.row_button(player, key)).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, picture, self.dialog()).await?;
        self.close_dialog().await
    }

    pub(super) async fn block_a_scores(&mut self) -> Step {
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

    // The Edit of a score's own row, since the competition's heading has an Edit before it, which
    // opens the competition's dialog.
    pub(super) async fn edit_score(&mut self) -> Step {
        Self::click(&self.row_button("26tp", "admin.scores.edit")).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, "edit-score-dialog", self.dialog())
            .await?;
        self.close_dialog().await
    }

    pub(super) async fn knockout(&mut self) -> Step {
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
}
