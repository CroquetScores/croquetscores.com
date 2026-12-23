//! The steps of `player_event_anonymising.feature`, in `player_event_anonymising.steps.rs`: the
//! commentaries, their comments and the manager notes, kept as anonymised.

use croquetscores_domain::id::uuid_of;
use cucumber::{given, then};
use serde_json::json;

use super::{Anonymising, Row, slug_of, stream_of};

// A scenario cannot write a line break inside a step's quotes, so it writes "\\n", which stands for
// one.
fn lines(text: &str) -> String {
    text.replace("\\n", "\n")
}

#[given(regex = r#"^the commentary "([^"]*)" is kept as started on "([^"]*)"$"#)]
pub(super) async fn commentary_started(world: &mut Anonymising, title: String, tournament: String) {
    world.start_commentary(&title, &tournament).await;
}

impl Anonymising {
    /// Keeps the commentary `title` as started on the tournament made as `tournament`.
    async fn start_commentary(&mut self, title: &str, tournament: &str) {
        let tournament = self.tournament_called(tournament);
        let stream = stream_of("commentary");
        let version = self
            .keep(
                &stream,
                "commentary-started",
                &json!({
                    "tournamentId": tournament,
                    "title": title,
                    "slug": slug_of(title),
                    "writer": "A Writer",
                }),
            )
            .await;
        self.commentary_started = Some((stream.clone(), version));
        self.commentaries
            .insert((tournament, title.to_owned()), stream);
    }

    /// The stream of the note added as `title` to the first tournament made, or to `tournament`.
    ///
    /// # Panics
    ///
    /// Where none was kept.
    pub(super) fn note(&self, title: &str, tournament: &str) -> String {
        let stream = if tournament.is_empty() {
            self.the_tournament()
        } else {
            self.tournament_called(tournament)
        };
        self.notes
            .get(&(stream, title.to_owned()))
            .unwrap_or_else(|| panic!("No note called {title} was kept."))
            .clone()
    }
}

#[given(regex = r#"^the comment "(.*)" is kept as added to "([^"]*)"(?: of "([^"]*)")?$"#)]
pub(super) async fn comment_added(
    world: &mut Anonymising,
    text: String,
    title: String,
    tournament: String,
) {
    let commentary = world.commentary(&title, &tournament);
    world.add_comment(&commentary, &lines(&text)).await;
}

#[given(expr = "the comment is kept as edited to say {string}")]
pub(super) async fn comment_edited(world: &mut Anonymising, text: String) {
    let (commentary, id) = world.comment.clone().expect("a comment");
    let version = world
        .keep(
            &commentary,
            "commentary-comment-edited",
            &json!({ "commentId": id, "text": lines(&text) }),
        )
        .await;
    world.comment_edited = Some((commentary, version));
}

#[given(expr = "a comment of {int} characters, beginning {string}, is kept as added to {string}")]
async fn long_comment_added(
    world: &mut Anonymising,
    length: usize,
    beginning: String,
    title: String,
) {
    let commentary = world.commentary(&title, "");
    // A space after the beginning, so that the words that fill the rest are words of their own.
    let text = format!(
        "{beginning} {}",
        "x".repeat(length - beginning.chars().count() - 1)
    );
    world.add_comment(&commentary, &text).await;
}

#[then(regex = r#"^the event that (added|edited) the comment holds the text "(.*)"$"#)]
async fn comment_holds(world: &mut Anonymising, which: String, text: String) {
    let at = if which == "added" {
        world.comment_added.clone()
    } else {
        world.comment_edited.clone()
    }
    .expect("the event was kept");
    let data = world.data_of(at).await;
    assert_eq!(data["text"].as_str(), Some(lines(&text).as_str()), "{data}");
}

#[then(expr = "the event that added the comment holds a text {int} characters long")]
async fn comment_is_long(world: &mut Anonymising, length: usize) {
    let at = world.comment_added.clone().expect("the event was kept");
    let data = world.data_of(at).await;
    let text = data["text"].as_str().expect("a text");
    assert!(
        !text.contains("Sam Someone"),
        "The comment still names the player."
    );
    assert_eq!(text.chars().count(), length);
}

#[then(
    regex = r#"^the events of the commentary "([^"]*)"(?: of "([^"]*)")? are kept exactly as they were noted$"#
)]
async fn commentary_kept(world: &mut Anonymising, title: String, tournament: String) {
    let stream = world.commentary(&title, &tournament);
    let rows: Vec<Row> = world
        .rows()
        .await
        .into_iter()
        .filter(|row| row.stream == stream)
        .collect();
    let noted: Vec<Row> = world
        .noted
        .iter()
        .filter(|row| row.stream == stream)
        .cloned()
        .collect();
    assert!(noted.len() > 1, "no comment of {title} was noted");
    assert_eq!(rows, noted);
}

#[then(expr = "the comment of {string} is read back as {string}")]
async fn comment_read_back(world: &mut Anonymising, title: String, text: String) {
    let commentary = world.commentary(&title, "");
    let pool = world.database().await.pool();
    let read: Vec<String> =
        sqlx::query_scalar("select text from commentary_comments where commentary_id = $1")
            .bind(commentary)
            .fetch_all(&pool)
            .await
            .expect("read");
    assert_eq!(read, vec![lines(&text)]);
}

#[given(expr = "the commentary is kept as retitled {string}")]
pub(super) async fn commentary_retitled(world: &mut Anonymising, title: String) {
    let (stream, _) = world.commentary_started.clone().expect("a commentary");
    let version = world
        .keep(
            &stream,
            "commentary-title-changed",
            &json!({ "title": title }),
        )
        .await;
    world.commentary_retitled = Some((stream, version));
}

#[given(
    expr = "a commentary titled with {int} characters, beginning {string}, is kept as started on {string}"
)]
async fn long_commentary_started(
    world: &mut Anonymising,
    length: usize,
    beginning: String,
    tournament: String,
) {
    // A space after the beginning, so that the words that fill the rest are words of their own.
    let title = format!(
        "{beginning} {}",
        "x".repeat(length - beginning.chars().count() - 1)
    );
    world.start_commentary(&title, &tournament).await;
}

#[then(
    regex = r#"^the event that (started|retitled) the commentary holds the (title|slug) "(.*)"$"#
)]
async fn commentary_holds(world: &mut Anonymising, which: String, field: String, value: String) {
    let at = if which == "started" {
        world.commentary_started.clone()
    } else {
        world.commentary_retitled.clone()
    }
    .expect("the event was kept");
    let data = world.data_of(at).await;
    assert_eq!(
        data[field.as_str()].as_str(),
        Some(value.as_str()),
        "{data}"
    );
}

#[then(expr = "the event that started the commentary holds a title {int} characters long")]
async fn commentary_title_is_long(world: &mut Anonymising, length: usize) {
    let at = world
        .commentary_started
        .clone()
        .expect("the event was kept");
    let data = world.data_of(at).await;
    let title = data["title"].as_str().expect("a title");
    assert!(
        !title.contains("Sam Someone"),
        "The title still names the player."
    );
    assert_eq!(title.chars().count(), length);
}

/// What the table `table` holds in `field` for the row `id`, read back as the site reads it.
async fn read_back(
    world: &mut Anonymising,
    table: &str,
    key: &str,
    id: &str,
    field: &str,
) -> String {
    let pool = world.database().await.pool();
    let sql = format!("select {field} from {table} where {key} = $1");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap_or_else(|failure| panic!("{id} is not read back from {table}: {failure}"))
}

#[then(
    regex = r#"^the commentary kept as "([^"]*)" is read back with the (title|slug) "(.*?)"( followed by its own id)?$"#
)]
async fn commentary_read_back(
    world: &mut Anonymising,
    title: String,
    field: String,
    value: String,
    own: String,
) {
    let stream = world.commentary(&title, "");
    let read = read_back(
        world,
        "commentaries_by_tournament",
        "commentary_id",
        &stream,
        &field,
    )
    .await;
    let wanted = if own.is_empty() {
        value
    } else {
        format!("{value}-{}", uuid_of(&stream))
    };
    assert_eq!(read, wanted);
}

#[given(expr = "the note {string} saying {string} is kept as added to {string}")]
pub(super) async fn note_added(
    world: &mut Anonymising,
    title: String,
    description: String,
    tournament: String,
) {
    let tournament = world.tournament_called(&tournament);
    let stream = stream_of("manager-note");
    let version = world
        .keep(
            &stream,
            "manager-note-added",
            &json!({
                "tournamentId": tournament,
                "title": title,
                "description": description,
                "slug": slug_of(&title),
            }),
        )
        .await;
    world.note_added = Some((stream.clone(), version));
    world.notes.insert((tournament, title), stream);
}

#[given(expr = "the note is kept as edited to {string} saying {string}")]
pub(super) async fn note_edited(world: &mut Anonymising, title: String, description: String) {
    let (stream, _) = world.note_added.clone().expect("a note");
    let version = world
        .keep(
            &stream,
            "manager-note-edited",
            &json!({ "title": title, "description": description }),
        )
        .await;
    world.note_edited = Some((stream, version));
}

#[then(
    regex = r#"^the event that (added|edited) the note holds the (title|description|slug) "(.*)"$"#
)]
async fn note_holds(world: &mut Anonymising, which: String, field: String, value: String) {
    let at = if which == "added" {
        world.note_added.clone()
    } else {
        world.note_edited.clone()
    }
    .expect("the event was kept");
    let data = world.data_of(at).await;
    assert_eq!(
        data[field.as_str()].as_str(),
        Some(value.as_str()),
        "{data}"
    );
}

#[then(
    regex = r#"^the note kept as "([^"]*)" is read back with the (title|description|slug) "(.*?)"( followed by its own id)?$"#
)]
async fn note_read_back(
    world: &mut Anonymising,
    title: String,
    field: String,
    value: String,
    own: String,
) {
    let stream = world.note(&title, "");
    let read = read_back(
        world,
        "manager_notes_by_tournament",
        "note_id",
        &stream,
        &field,
    )
    .await;
    let wanted = if own.is_empty() {
        value
    } else {
        format!("{value}-{}", uuid_of(&stream))
    };
    assert_eq!(read, wanted);
}

#[then(expr = "the events of the note {string} of {string} are kept exactly as they were noted")]
async fn note_kept(world: &mut Anonymising, title: String, tournament: String) {
    let stream = world.note(&title, &tournament);
    let rows: Vec<Row> = world
        .rows()
        .await
        .into_iter()
        .filter(|row| row.stream == stream)
        .collect();
    let noted: Vec<Row> = world
        .noted
        .iter()
        .filter(|row| row.stream == stream)
        .cloned()
        .collect();
    assert!(!noted.is_empty(), "nothing of the note {title} was noted");
    assert_eq!(rows, noted);
}
