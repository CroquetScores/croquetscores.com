//! The walk through the guide for tournament managers, in `help_screenshots/walk.rs`: the
//! "Spring Open" created, and its players added, archived, paired and edited.

use super::super::pictures::STANDARD;

use super::{DIALOG, SPRING_OPEN, Step, Walk, settle};

impl Walk {
    // The new tournament form, filled in, and then created.
    pub(super) async fn new_spring_open(&mut self) -> Step {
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

    pub(super) async fn players(&mut self) -> Step {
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
    pub(super) async fn archive_lee(&mut self) -> Step {
        Self::click(&self.row_button("Lee Mistake", "admin.players.archive")).await?;
        settle().await;
        self.shoot(STANDARD, "players-tab", self.panel()).await
    }

    // The Add Pair dialog, with two players chosen and then cancelled, so that the tournament
    // goes on with the players it has.
    pub(super) async fn add_pair(&mut self) -> Step {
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

    pub(super) async fn edit_player(&mut self) -> Step {
        Self::click(&self.row_button("Sam Someone", "admin.players.edit")).await?;
        self.wait_for(DIALOG).await?;
        self.shoot(STANDARD, "edit-player-dialog", self.dialog())
            .await?;
        self.close_dialog().await
    }
}
