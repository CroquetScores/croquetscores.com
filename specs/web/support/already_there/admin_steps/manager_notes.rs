//! What the admin's scenarios say is already there, in `support/already_there/admin_steps.rs`: its
//! manager notes.

use super::super::super::on_pages::tournament_page::retried;
use super::super::super::running::kept::{KeptNote, competition_held, kept_of, notes_of};
use super::super::super::world::WebWorld;
use cucumber::then;

use super::{Found, competition_of};

async fn note_called(world: &WebWorld, title: &str, tournament: &str) -> Found<KeptNote> {
    notes_of(world, tournament)
        .await
        .into_iter()
        .find(|each| each.title == title && !each.deleted)
        .ok_or_else(|| format!("{tournament} has no note {title}."))
}

#[then(expr = "{string} has the manager note {string}")]
async fn has_the_manager_note(world: &mut WebWorld, tournament: String, title: String) {
    let world = &*world;
    retried(|| async { note_called(world, &title, &tournament).await.map(|_| ()) }).await;
}

#[then(expr = "{string} has no manager notes")]
async fn has_no_manager_notes(world: &mut WebWorld, tournament: String) {
    let world = &*world;
    retried(|| async {
        let titles: Vec<String> = notes_of(world, &tournament)
            .await
            .into_iter()
            .filter(|each| !each.deleted)
            .map(|each| each.title)
            .collect();
        if titles.is_empty() {
            Ok(())
        } else {
            Err(format!("{tournament} has the notes {titles:?}."))
        }
    })
    .await;
}

#[then(expr = "the manager note {string} of {string} says {string}")]
async fn the_manager_note_says(
    world: &mut WebWorld,
    title: String,
    tournament: String,
    said: String,
) {
    let world = &*world;
    retried(|| async {
        let note = note_called(world, &title, &tournament).await?;
        if note.description.as_deref() == Some(said.as_str()) {
            Ok(())
        } else {
            Err(format!(
                "{title} says {:?}, not {said:?}.",
                note.description
            ))
        }
    })
    .await;
}

#[then(expr = "the manager note {string} of {string} says nothing more")]
async fn the_manager_note_says_nothing_more(
    world: &mut WebWorld,
    title: String,
    tournament: String,
) {
    let world = &*world;
    retried(|| async {
        let note = note_called(world, &title, &tournament).await?;
        match note.description {
            None => Ok(()),
            Some(said) => Err(format!("{title} says {said:?}.")),
        }
    })
    .await;
}

// Whether a player has been withdrawn from a competition, by their name.
async fn withdrawn_from(
    world: &WebWorld,
    player: &str,
    competition: &str,
    tournament: &str,
    withdrawn: bool,
) {
    retried(|| async {
        let kept = kept_of(world, tournament).await;
        let held = competition_held(&competition_of(&kept, tournament, competition)?.id).await;
        let entered = held
            .players
            .iter()
            .find(|each| {
                kept.players
                    .iter()
                    .find(|one| one.id == each.tournament_player)
                    .is_some_and(|one| one.name == player)
            })
            .ok_or_else(|| format!("{player} is not in {competition}."))?;
        if entered.withdrawn == withdrawn {
            Ok(())
        } else {
            Err(format!(
                "{player} is withdrawn: {}, not {withdrawn}.",
                entered.withdrawn
            ))
        }
    })
    .await;
}

#[then(expr = "{string} is withdrawn from {string} of {string}")]
async fn is_withdrawn_from(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    withdrawn_from(world, &player, &competition, &tournament, true).await;
}

#[then(expr = "{string} is not withdrawn from {string} of {string}")]
async fn is_not_withdrawn_from(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    withdrawn_from(world, &player, &competition, &tournament, false).await;
}
