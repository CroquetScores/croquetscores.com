//! The steps of anonymising players, in `support/tournaments/anonymising/anonymising_players.rs`:
//! the commentaries and notes the name is taken out of.

use crate::accounts::Accounts;
use croquetscores_application::operations::tournaments::anonymising::players_to_anonymise::{
    WritingKind, WritingToAnonymise,
};
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::anonymised_player::{
    anonymised_name_of, anonymised_slug_of,
};
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId};
use croquetscores_domain::tournaments::manager_note::{ManagerNote, ManagerNoteId};
use cucumber::{given, then, when};
use std::str::FromStr;

/// What the scenario calls a kind of writing: `commentary` or `note`.
fn kind_said(kind: WritingKind) -> &'static str {
    match kind {
        WritingKind::Commentary => "commentary",
        WritingKind::Note => "note",
    }
}

impl Accounts {
    /// The commentaries and notes the last search found.
    fn writing_found(&self) -> &[WritingToAnonymise] {
        &self.found_to_anonymise().writing
    }

    /// The writing found of `kind` called `title`, of the tournament created as `tournament`.
    fn writing_found_called(
        &self,
        kind: &str,
        title: &str,
        tournament: &str,
    ) -> Option<&WritingToAnonymise> {
        let id = self.tournament_named(tournament);
        self.writing_found().iter().find(|found| {
            kind_said(found.kind) == kind
                && found.title == title
                && found.tournament_id == id.value()
        })
    }

    /// The id of the `kind` first called `title` of the tournament created as `tournament`: as it
    /// was chosen where it was, since the name may since have been taken out of its title, and
    /// otherwise as it is called now.
    async fn first_called(&self, kind: &str, title: &str, tournament: &str) -> String {
        if let Some((.., id)) =
            self.tournaments
                .writing_chosen
                .iter()
                .find(|(chosen, called, created, _)| {
                    chosen == kind && called == title && created == tournament
                })
        {
            return id.clone();
        }
        let id = self.tournament_named(tournament);
        if kind == "commentary" {
            self.commentary_in(&id, title).await.value().to_owned()
        } else {
            self.manager_note_in(&id, title).await.value().to_owned()
        }
    }

    /// The commentary first called `title` of `tournament`, as its events now make it.
    async fn commentary_first_called(&self, title: &str, tournament: &str) -> Commentary {
        let id = CommentaryId::from_str(&self.first_called("commentary", title, tournament).await)
            .expect("a commentary's id");
        self.commentaries_keeping()
            .commentary(&id)
            .await
            .unwrap_or_else(|| panic!("Nothing is kept of the commentary {title}."))
    }

    /// The note first called `title` of `tournament`, as its events now make it.
    async fn note_first_called(&self, title: &str, tournament: &str) -> ManagerNote {
        let id = ManagerNoteId::from_str(&self.first_called("note", title, tournament).await)
            .expect("a note's id");
        self.manager_notes_keeping()
            .manager_note(&id)
            .await
            .unwrap_or_else(|| panic!("Nothing is kept of the note {title}."))
    }

    /// What the last anonymising kept calls the person in the writing it took the name out of.
    async fn last_anonymous_name(&self) -> String {
        anonymised_name_of(self.last_anonymising().await.id().uuid())
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^(the|no) (commentary|note) "([^"]*)" of "([^"]*)" is found to anonymise$"#)]
fn writing_found(
    world: &mut Accounts,
    the: String,
    kind: String,
    title: String,
    tournament: String,
) {
    let found = world
        .writing_found_called(&kind, &title, &tournament)
        .is_some();
    assert_eq!(found, the == "the", "{:?}", world.writing_found());
}

#[then(regex = r"^(\d+) (?:commentary or note is|commentaries or notes are) found to anonymise$")]
fn so_much_writing_found(world: &mut Accounts, count: usize) {
    assert_eq!(
        world.writing_found().len(),
        count,
        "{:?}",
        world.writing_found()
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the commentary {string} found to anonymise is of {string}, which starts on {string}, on {string}"
)]
fn writing_found_of(
    world: &mut Accounts,
    title: String,
    tournament: String,
    starts: String,
    website: String,
) {
    let found = world
        .writing_found()
        .iter()
        .find(|found| found.title == title)
        .unwrap_or_else(|| panic!("{title} was not found."));
    assert_eq!(
        (
            found.tournament.as_str(),
            found.starts.as_str(),
            found.website.as_str()
        ),
        (tournament.as_str(), starts.as_str(), website.as_str())
    );
}

#[then("it is said that more commentaries and notes were found")]
fn more_writing_found(world: &mut Accounts) {
    assert!(world.found_to_anonymise().more_writing);
}

/// Starts `count` commentaries on the tournament `name`, each titled `title` and a number, as the
/// account that created it.
///
/// # Panics
///
/// Where starting one fails, or as `has_started_the_commentary` says.
#[given(
    expr = "{int} commentaries titled {string} followed by a number have been started on {string}"
)]
async fn so_many_commentaries(world: &mut Accounts, count: usize, title: String, name: String) {
    let tournament = world.tournament_named(&name);
    let account = world.account_id_for("organiser@example.com");
    for number in 1..=count {
        let command = world.start_of(
            account.value(),
            tournament.value(),
            &format!("{title} {number}"),
        );
        world.mediator().send(command).await.expect("started");
    }
}

/// Takes the name searched for out of every commentary and note the last search found, as the
/// account registered for `address`.
#[when(
    expr = "the reader signed in to the account for {string} anonymises the commentaries and notes found"
)]
async fn anonymises_writing_found(world: &mut Accounts, address: String) {
    let found: Vec<(String, String, String, String)> = world
        .writing_found()
        .iter()
        .map(|found| {
            (
                kind_said(found.kind).to_owned(),
                found.title.clone(),
                found.tournament.clone(),
                found.id.clone(),
            )
        })
        .collect();
    world.tournaments.writing_chosen.extend(found);
    world.tournaments.name_to_take_out = world.tournaments.searched_for.clone();
    world.anonymise_the_chosen(&address).await;
}

#[then(expr = "the commentary first called {string} of {string} no longer says {string}")]
async fn no_longer_says(world: &mut Accounts, title: String, tournament: String, name: String) {
    let commentary = world.commentary_first_called(&title, &tournament).await;
    assert!(
        !commentary.title().as_str().contains(&name),
        "{}",
        commentary.title()
    );
}

#[given(expr = "the name to take out is {string}")]
pub(super) fn name_to_take_out(world: &mut Accounts, name: String) {
    world.tournaments.name_to_take_out = name;
}

#[given(
    regex = r#"^the (commentary|note) "([^"]*)" of "([^"]*)" is chosen to have the name taken out$"#
)]
pub(super) async fn writing_chosen(
    world: &mut Accounts,
    kind: String,
    title: String,
    tournament: String,
) {
    let id = world.first_called(&kind, &title, &tournament).await;
    world
        .tournaments
        .writing_chosen
        .push((kind, title, tournament, id));
}

#[given(regex = r"^a (commentary|note) there is not is chosen to have the name taken out$")]
fn writing_of_none_chosen(world: &mut Accounts, kind: String) {
    let id = if kind == "commentary" {
        CommentaryId::mint().value().to_owned()
    } else {
        ManagerNoteId::mint().value().to_owned()
    };
    world
        .tournaments
        .writing_chosen
        .push((kind, String::new(), String::new(), id));
}

#[then(
    regex = r#"^the comments of the commentary first called "([^"]*)" of "([^"]*)" say "(.*)", where \{name\} is the last anonymising's anonymous name$"#
)]
async fn comments_say(world: &mut Accounts, title: String, tournament: String, said: String) {
    let commentary = world.commentary_first_called(&title, &tournament).await;
    let expected = said.replace("{name}", &world.last_anonymous_name().await);
    let comments: Vec<String> = commentary
        .comments()
        .iter()
        .map(|comment| comment.text.to_string())
        .collect();
    assert_eq!(comments, vec![expected]);
}

#[then(
    regex = r#"^the commentary first called "([^"]*)" of "([^"]*)" is called "(.*?)"(, where \{name\} is the last anonymising's anonymous name)?$"#
)]
async fn commentary_called(
    world: &mut Accounts,
    title: String,
    tournament: String,
    called: String,
    anonymous: String,
) {
    let commentary = world.commentary_first_called(&title, &tournament).await;
    let expected = if anonymous.is_empty() {
        called
    } else {
        called.replace("{name}", &world.last_anonymous_name().await)
    };
    assert_eq!(commentary.title().as_str(), expected);
}

#[then(
    regex = r#"^the commentary first called "([^"]*)" of "([^"]*)" is found at "(.*)", where \{slug\} is the last anonymising's anonymous slug$"#
)]
async fn commentary_found_at(
    world: &mut Accounts,
    title: String,
    tournament: String,
    slug: String,
) {
    let commentary = world.commentary_first_called(&title, &tournament).await;
    let anonymous = anonymised_slug_of(world.last_anonymising().await.id().uuid());
    assert_eq!(
        commentary.slug().as_str(),
        slug.replace("{slug}", &anonymous)
    );
}

#[then(
    regex = r#"^the note first called "([^"]*)" of "([^"]*)" is called "(.*)" and says "(.*)", where \{name\} is the last anonymising's anonymous name$"#
)]
async fn note_called(
    world: &mut Accounts,
    title: String,
    tournament: String,
    called: String,
    says: String,
) {
    let note = world.note_first_called(&title, &tournament).await;
    let anonymous = world.last_anonymous_name().await;
    assert_eq!(note.title().as_str(), called.replace("{name}", &anonymous));
    assert_eq!(
        note.description().map(|said| said.as_str().to_owned()),
        Some(says.replace("{name}", &anonymous))
    );
}

#[then(expr = "no event kept holds {string}")]
async fn no_event_kept_holds(world: &mut Accounts, words: String) {
    let mut events: Vec<Event> = Vec::new();
    for (kind, .., id) in &world.tournaments.writing_chosen {
        if kind == "commentary" {
            let id = CommentaryId::from_str(id).expect("a commentary's id");
            events.extend(world.commentaries_keeping().commentary_events(&id).await);
        } else {
            let id = ManagerNoteId::from_str(id).expect("a note's id");
            events.extend(world.manager_notes_keeping().manager_note_events(&id).await);
        }
    }
    let kept = world.tournaments_keeping().anonymisings_kept().await;
    for stream in kept {
        events.extend(world.tournaments_keeping().stream_events(&stream).await);
    }
    assert!(!events.is_empty(), "no event was read");
    for event in events {
        let said = format!("{event:?}");
        assert!(!said.contains(&words), "{said}");
    }
}

#[then(
    regex = r#"^the last anonymising recorded chose the (commentary|note) first called "([^"]*)" of "([^"]*)"$"#
)]
async fn last_anonymising_chose_writing(
    world: &mut Accounts,
    kind: String,
    title: String,
    tournament: String,
) {
    let id = world.first_called(&kind, &title, &tournament).await;
    let anonymising = world.last_anonymising().await;
    let writing = anonymising.writing();
    let chose = if kind == "commentary" {
        writing
            .commentaries
            .iter()
            .any(|chosen| chosen.value() == id)
    } else {
        writing.notes.iter().any(|chosen| chosen.value() == id)
    };
    assert!(chose, "{writing:?}");
}
