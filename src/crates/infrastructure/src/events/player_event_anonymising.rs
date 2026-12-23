//! A player's name rewritten out of their tournament's events as they are anonymised.
//!
//! A kept event is never changed, but for two exceptions, each made so that nothing of a person is
//! kept: forgetting an account (`account_event_sealing.rs`) and this. In the transaction that keeps
//! the event recording that a player was anonymised, the name, the slug and the world ranking name
//! in the events of the tournament that added and updated that player are rewritten to what an
//! anonymised player is called (`anonymised_player.rs` in the domain), the world ranking player
//! they were tied to is taken out, and nothing else of any event is changed (`player_event_anonymising.feature`). A tournament's events are not encrypted, so they
//! are rewritten as they are kept, as plain text.
//!
//! What people wrote of the tournament, its commentaries' titles and comments and its manager notes,
//! may name the player: in the same transaction, each name the player's events held before they were
//! rewritten is rewritten wherever any of it says it, in the events that wrote and changed it, in the
//! slugs made from its titles, and in it as it is read. That is rewritten here, rather than by the
//! read models, since only here are the names the player had known: their events no longer hold them
//! once this is done.

use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::anonymising::anonymise_players::TakesNameOutOfWriting;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::{
    anonymised_in_slug, anonymised_in_writing, anonymised_name_of, anonymised_slug_of,
    names_written,
};
use croquetscores_domain::tournaments::commentary::CommentaryId;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::value_objects::{
    comment_text, commentary_title, manager_note_description, manager_note_title,
};
use serde_json::Value;
use sqlx::Row;

use crate::database::unit_of_work::UnitOfWork;
use crate::events::event_registry::KeptEvent;
use crate::postgres::event_store::KeptEventSealing;

/// The kinds of tournament event that hold a player's name, and the fields that hold it. A new
/// version of one of these is added here with its fields, or anonymising a player would leave
/// their name in it, and its tie to a world ranking player is taken out as `TAKEN_OUT` says, under
/// whatever name the new version gives it.
pub const REWRITTEN: &[(&str, &[&str])] = &[
    (
        "tournament-player-added",
        &["name", "slug", "worldRankingName"],
    ),
    ("tournament-player-updated", &["name", "worldRankingName"]),
    (
        "tournament-team-player-added",
        &["name", "slug", "worldRankingName"],
    ),
    (
        "tournament-team-player-updated",
        &["name", "worldRankingName"],
    ),
    (
        "tournament-player-updated-v2",
        &["name", "worldRankingName"],
    ),
    (
        "tournament-team-player-updated-v2",
        &["name", "worldRankingName"],
    ),
    // What a pair with one side anonymised is called holds the partner's name, which is taken out
    // when the partner is anonymised too.
    ("tournament-player-anonymised", &["name"]),
];

/// The kinds of event of a tournament's commentaries and manager notes that hold what a person wrote,
/// and the fields that hold it, or the slug made from it, in which whatever names the player is
/// rewritten. A new version of one of these is added here, or anonymising a player would leave their
/// name in what it holds.
pub const WRITING_REWRITTEN: &[(&str, &[&str])] = &[
    ("commentary-started", &["title", "slug"]),
    ("commentary-title-changed", &["title"]),
    ("commentary-comment-added", &["text"]),
    ("commentary-comment-edited", &["text"]),
    ("manager-note-added", &["title", "description", "slug"]),
    ("manager-note-edited", &["title", "description"]),
];

// The kinds that begin a commentary's stream and a note's, which say the tournament it is of and the
// slug it is found at.
const COMMENTARY_STARTED: &str = "commentary-started";
const NOTE_ADDED: &str = "manager-note-added";

// The longest the field `field` of the kind `kind` may be, in characters as a reader counts them.
fn most_of(kind: &str, field: &str) -> usize {
    match field {
        "text" => comment_text::MOST_CHARACTERS,
        "description" => manager_note_description::MOST_CHARACTERS,
        _ if kind.starts_with("manager-note") => manager_note_title::MOST_CHARACTERS,
        _ => commentary_title::MOST_CHARACTERS,
    }
}

fn fields_written_in(kind: &str) -> &'static [&'static str] {
    WRITING_REWRITTEN
        .iter()
        .find(|(name, _)| *name == kind)
        .map_or(&[], |(_, fields)| *fields)
}

// One event of a tournament's commentary or note, as it is rewritten.
struct Written {
    stream: String,
    version: i32,
    name: String,
    data: Value,
    changed: bool,
}

impl Written {
    fn set(&mut self, field: &str, to: String) {
        self.data[field] = Value::String(to);
        self.changed = true;
    }
}

// The uuid in a stream's id, which nothing else has.
fn uuid_in(stream: &str) -> &str {
    stream.split_once('/').map_or(stream, |(_, uuid)| uuid)
}

// Each slug made by `begun`, the kind that begins a stream, of the streams `chosen` says, rewritten as
// `names` say, followed by the
// uuid in its stream's id where another stream begun by the same kind already has it. Taken in the
// order the streams were begun, so that the first keeps the slug it is rewritten to.
fn rewrite_slugs(
    written: &mut [Written],
    begun: &str,
    names: &[(String, String)],
    chosen: &dyn Fn(&str) -> bool,
) {
    let starts: Vec<usize> = (0..written.len())
        .filter(|at| written[*at].name == begun)
        .collect();
    for at in &starts {
        if !chosen(&written[*at].stream) {
            continue;
        }
        let Some(slug) = text_of(&written[*at].data, "slug").map(str::to_owned) else {
            continue;
        };
        let mut rewritten = anonymised_in_slug(&slug, names);
        if rewritten == slug {
            continue;
        }
        let taken = starts.iter().any(|other| {
            other != at && text_of(&written[*other].data, "slug") == Some(rewritten.as_str())
        });
        if taken {
            rewritten = format!("{rewritten}-{}", uuid_in(&written[*at].stream));
        }
        written[*at].set("slug", rewritten);
    }
}

// Where each commentary's title, as the last of its events to give it one has it, is the same as
// another's however it is capitalised once rewritten, the title followed by " (2)", or the first
// number after that no other has, cut to fit the longest a title may be. Taken in the order the
// commentaries were started, so that the first keeps the title it is rewritten to.
fn keep_titles_apart(written: &mut [Written], titled_before: &[(String, String)]) {
    let mut streams: Vec<String> = Vec::new();
    for each in written.iter() {
        if each.name == COMMENTARY_STARTED && !streams.contains(&each.stream) {
            streams.push(each.stream.clone());
        }
    }
    let last_titled = |written: &[Written], stream: &str| {
        written.iter().rposition(|each| {
            each.stream == stream
                && text_of(&each.data, "title").is_some()
                && each.name.starts_with("commentary-")
        })
    };
    for stream in &streams {
        let Some(at) = last_titled(written, stream) else {
            continue;
        };
        let title = text_of(&written[at].data, "title")
            .unwrap_or_default()
            .to_owned();
        let before = titled_before
            .iter()
            .find(|(titled, _)| titled == stream)
            .map(|(_, title)| title.as_str());
        if before == Some(title.as_str()) {
            continue;
        }
        // A commentary started before has the title it was rewritten and moved apart to; one started
        // after is not yet moved apart, and has the title it had before.
        let place = streams.iter().position(|each| each == stream);
        let others: Vec<String> = streams
            .iter()
            .enumerate()
            .filter(|(_, other)| *other != stream)
            .filter_map(|(at, other)| {
                if Some(at) < place {
                    last_titled(written, other)
                        .and_then(|other| text_of(&written[other].data, "title"))
                        .map(str::to_owned)
                } else {
                    titled_before
                        .iter()
                        .find(|(titled, _)| titled == other)
                        .map(|(_, title)| title.clone())
                }
            })
            .map(|title| title.to_lowercase())
            .collect();
        if !others.contains(&title.to_lowercase()) {
            continue;
        }
        // Fewer others than numbers tried, so one of them is free.
        let apart = (2..=others.len() + 2)
            .map(|number| {
                let ending = format!(" ({number})");
                let room = commentary_title::MOST_CHARACTERS - ending.chars().count();
                let base: String = title.chars().take(room).collect();
                format!("{}{ending}", base.trim_end())
            })
            .find(|candidate| !others.contains(&candidate.to_lowercase()))
            .expect("a number no other has");
        written[at].set("title", apart);
    }
}

/// The field of each of those kinds that ties the player to a world ranking player, taken out
/// rather than rewritten, since what it holds says who in the rankings they are and there is no
/// anonymous world ranking player to tie them to. It is left out, as it is for a player tied to
/// nobody, since an event's field that is there is never null.
pub const TAKEN_OUT: &str = "worldRankingPlayerId";

// The kinds that record a player being anonymised, each with the kinds of its player's events
// that are rewritten when it is kept: a tournament's own player's, or a team's player's.
const ANONYMISING: &[(&str, &[&str])] = &[
    (
        "tournament-player-anonymised",
        &[
            "tournament-player-added",
            "tournament-player-updated",
            "tournament-player-updated-v2",
            "tournament-player-anonymised",
        ],
    ),
    (
        "tournament-team-player-anonymised",
        &[
            "tournament-team-player-added",
            "tournament-team-player-updated",
            "tournament-team-player-updated-v2",
        ],
    ),
];

fn rewritten_in(kind: &str) -> Option<&'static [&'static str]> {
    REWRITTEN
        .iter()
        .find(|(name, _)| *name == kind)
        .map(|(_, fields)| *fields)
}

fn text_of<'a>(data: &'a Value, field: &str) -> Option<&'a str> {
    data.get(field).and_then(Value::as_str)
}

// The names the event `name` saying `data` holds of its player: their name and their world ranking
// name, where it says them, and not the slug made from the name.
fn names_in(name: &str, data: &Value) -> Vec<String> {
    rewritten_in(name)
        .unwrap_or_default()
        .iter()
        .filter(|field| **field != "slug")
        .filter_map(|field| text_of(data, field))
        .map(str::to_owned)
        .collect()
}

// A player being anonymised: the kinds of their events, their team where they are in one, and
// their id, as the event recording it wrote them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Anonymised {
    kinds: &'static [&'static str],
    team: Option<String>,
    player: String,
    // What a pair with one side anonymised is called, which the event holds since it says the
    // partner's name and cannot be said from the id; nothing for a player anonymised whole.
    called: Option<String>,
}

impl Anonymised {
    fn of(kept: &KeptEvent) -> Option<Self> {
        let (_, kinds) = ANONYMISING.iter().find(|(name, _)| *name == kept.name)?;
        Some(Self {
            kinds,
            team: text_of(&kept.data, "teamId").map(str::to_owned),
            player: text_of(&kept.data, "playerId")?.to_owned(),
            called: text_of(&kept.data, "name").map(str::to_owned),
        })
    }

    // Whether `kept` is one of this player's events that holds their name: of one of the kinds,
    // naming the player, and their team where they are in one.
    fn holds_the_name_in(&self, name: &str, data: &Value) -> bool {
        self.kinds.contains(&name)
            && text_of(data, "playerId") == Some(self.player.as_str())
            && self
                .team
                .as_deref()
                .is_none_or(|team| text_of(data, "teamId") == Some(team))
    }

    fn replacement(&self, field: &str) -> String {
        let uuid = uuid_of(&self.player);
        if field == "slug" {
            anonymised_slug_of(uuid)
        } else {
            self.called
                .clone()
                .unwrap_or_else(|| anonymised_name_of(uuid))
        }
    }

    // `data` with every field that holds the player's name holding what an anonymised player is
    // called instead, and the world ranking player they were tied to taken out, and whether anything
    // was changed. A field that is not there, or is null, is
    // left as it is: a world ranking name never given is none, and the player is known in the
    // rankings by their name, which is now the anonymous one. One that already holds what it is to
    // be is left too, so that anonymising twice writes nothing the second time.
    fn rewrite(&self, name: &str, data: &mut Value) -> bool {
        let mut changed = false;
        for field in rewritten_in(name).unwrap_or_default() {
            let Some(kept) = text_of(data, field) else {
                continue;
            };
            let replacement = self.replacement(field);
            if kept == replacement {
                continue;
            }
            data[*field] = Value::String(replacement);
            changed = true;
        }
        if let Some(fields) = data.as_object_mut()
            && fields.remove(TAKEN_OUT).is_some()
        {
            changed = true;
        }
        changed
    }
}

/// The rewriting of a tournament's events as one of its players is anonymised.
#[derive(Debug)]
pub struct PlayerEventAnonymising {
    unit_of_work: Arc<UnitOfWork>,
}

impl PlayerEventAnonymising {
    /// Rewriting on the connection `unit_of_work` gives the request being served.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    // Every event of `stream` already kept that holds the name of `anonymised`, rewritten, each in
    // place, under the version it was kept as, and the names they held before they were.
    async fn rewrite_kept(
        &self,
        stream: &str,
        anonymised: &Anonymised,
    ) -> Result<Vec<String>, Failure> {
        let rows = sqlx::query(
            "select version, name, data from events
              where stream_id = $1 and name = any($2) and data->>'playerId' = $3
              order by version",
        )
        .bind(stream)
        .bind(anonymised.kinds)
        .bind(&anonymised.player)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let mut known = Vec::new();
        for row in rows {
            let version: i32 = row.try_get("version")?;
            let name: String = row.try_get("name")?;
            let mut data: Value = row.try_get("data")?;
            if !anonymised.holds_the_name_in(&name, &data) {
                continue;
            }
            known.extend(names_in(&name, &data));
            if !anonymised.rewrite(&name, &mut data) {
                continue;
            }
            sqlx::query("update events set data = $3 where stream_id = $1 and version = $2")
                .bind(stream)
                .bind(version)
                .bind(&data)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
        }
        Ok(known)
    }

    // Everything written of the tournament `stream` in its commentaries and notes rewritten not to
    // say any name of `known`, the names `anonymised` had, in the events that wrote and changed it,
    // each in place, and as it is read.
    async fn rewrite_writing(
        &self,
        stream: &str,
        anonymised: &Anonymised,
        known: &[String],
    ) -> Result<(), Failure> {
        let names = names_written(
            known,
            uuid_of(&anonymised.player),
            anonymised.called.as_deref(),
        );
        if names.is_empty() {
            return Ok(());
        }
        self.rewrite_writing_of(stream, &names, None).await
    }

    // What the commentaries and notes of the tournament `stream` say rewritten as `names` say, in
    // the events that wrote and changed it, each in place, and as it is read: all of them, or only
    // the streams of `only`. Every one of the tournament's is read, so that a title or a slug
    // rewritten is kept apart from all the others.
    async fn rewrite_writing_of(
        &self,
        stream: &str,
        names: &[(String, String)],
        only: Option<&[String]>,
    ) -> Result<(), Failure> {
        let names = names.to_vec();
        let kinds: Vec<&str> = WRITING_REWRITTEN.iter().map(|(kind, _)| *kind).collect();
        let rows = sqlx::query(
            "select stream_id, version, name, data from events
              where name = any($2)
                and stream_id in (select stream_id from events
                                   where name in ('commentary-started', 'manager-note-added')
                                     and data->>'tournamentId' = $1)
              order by id",
        )
        .bind(stream)
        .bind(&kinds)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let mut written = Vec::with_capacity(rows.len());
        for row in rows {
            written.push(Written {
                stream: row.try_get("stream_id")?,
                version: row.try_get("version")?,
                name: row.try_get("name")?,
                data: row.try_get("data")?,
                changed: false,
            });
        }
        // Each commentary's title before anything is rewritten, so that only a title rewritten is
        // moved apart from another.
        let titled_before: Vec<(String, String)> = written
            .iter()
            .filter(|each| each.name.starts_with("commentary-"))
            .filter_map(|each| {
                text_of(&each.data, "title").map(|title| (each.stream.clone(), title.to_owned()))
            })
            .rev()
            .fold(Vec::new(), |mut titles, (stream, title)| {
                if titles.iter().all(|(titled, _)| *titled != stream) {
                    titles.push((stream, title));
                }
                titles
            });
        let chosen = |stream: &str| only.is_none_or(|only| only.iter().any(|one| one == stream));
        for each in written.iter_mut().filter(|each| chosen(&each.stream)) {
            for field in fields_written_in(&each.name) {
                if *field == "slug" {
                    continue;
                }
                let Some(said) = text_of(&each.data, field) else {
                    continue;
                };
                let rewritten = anonymised_in_writing(said, &names, most_of(&each.name, field));
                if rewritten != said {
                    each.set(field, rewritten);
                }
            }
        }
        rewrite_slugs(&mut written, COMMENTARY_STARTED, &names, &chosen);
        rewrite_slugs(&mut written, NOTE_ADDED, &names, &chosen);
        keep_titles_apart(&mut written, &titled_before);
        for each in written.iter().filter(|each| each.changed) {
            sqlx::query("update events set data = $3 where stream_id = $1 and version = $2")
                .bind(&each.stream)
                .bind(each.version)
                .bind(&each.data)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
        }
        self.rewrite_read(&written, &names).await
    }

    // The commentaries, their comments and the notes, as they are read, holding what `written`, their
    // events as they were rewritten, now say, and every comment rewritten as `names` say.
    async fn rewrite_read(
        &self,
        written: &[Written],
        names: &[(String, String)],
    ) -> Result<(), Failure> {
        let mut streams: Vec<&str> = Vec::new();
        for each in written.iter().filter(|each| each.changed) {
            if !streams.contains(&each.stream.as_str()) {
                streams.push(&each.stream);
            }
        }
        for stream in streams {
            let said = |field: &str| {
                written
                    .iter()
                    .rev()
                    .filter(|each| each.stream == stream)
                    .find_map(|each| text_of(&each.data, field))
                    .map(str::to_owned)
            };
            let begun = written
                .iter()
                .find(|each| each.stream == stream)
                .map(|each| each.name.as_str());
            if begun == Some(COMMENTARY_STARTED) {
                sqlx::query(
                    "update commentaries_by_tournament set title = $2, slug = $3
                      where commentary_id = $1",
                )
                .bind(stream)
                .bind(said("title"))
                .bind(said("slug"))
                .execute(self.unit_of_work.connection()?.get())
                .await?;
                let read = sqlx::query(
                    "select comment_id, text from commentary_comments where commentary_id = $1",
                )
                .bind(stream)
                .fetch_all(self.unit_of_work.connection()?.get())
                .await?;
                for row in read {
                    let comment: String = row.try_get("comment_id")?;
                    let text: String = row.try_get("text")?;
                    let rewritten =
                        anonymised_in_writing(&text, names, comment_text::MOST_CHARACTERS);
                    if rewritten == text {
                        continue;
                    }
                    sqlx::query(
                        "update commentary_comments set text = $3
                          where commentary_id = $1 and comment_id = $2",
                    )
                    .bind(stream)
                    .bind(&comment)
                    .bind(&rewritten)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
            } else if begun == Some(NOTE_ADDED) {
                sqlx::query(
                    "update manager_notes_by_tournament set title = $2, description = $3, slug = $4
                      where note_id = $1",
                )
                .bind(stream)
                .bind(said("title"))
                .bind(said("description"))
                .bind(said("slug"))
                .execute(self.unit_of_work.connection()?.get())
                .await?;
            }
        }
        Ok(())
    }
}

#[async_trait]
impl KeptEventSealing for PlayerEventAnonymising {
    // A player anonymised in this append keeps nothing of their name from it either: what the
    // events appended beside the anonymising say of the name is kept as the anonymous one, as the
    // events already kept are rewritten to.
    async fn seal_all(
        &self,
        stream: &str,
        kept: Vec<KeptEvent>,
    ) -> Result<Vec<KeptEvent>, Failure> {
        // An append that anonymises nobody is kept as it was written down, and nothing is read for
        // it.
        let anonymised: Vec<Anonymised> = kept
            .iter()
            .filter_map(Anonymised::of)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        if anonymised.is_empty() {
            return Ok(kept);
        }
        for player in &anonymised {
            let mut known = self.rewrite_kept(stream, player).await?;
            known.extend(
                kept.iter()
                    .filter(|event| player.holds_the_name_in(&event.name, &event.data))
                    .flat_map(|event| names_in(&event.name, &event.data)),
            );
            self.rewrite_writing(stream, player, &known).await?;
        }
        Ok(kept
            .into_iter()
            .map(|mut event| {
                for player in &anonymised {
                    if player.holds_the_name_in(&event.name, &event.data) {
                        player.rewrite(&event.name, &mut event.data);
                    }
                }
                event
            })
            .collect())
    }

    // Nothing is sealed, so what was kept is what is read.
    async fn open_all(
        &self,
        _stream: &str,
        kept: Vec<KeptEvent>,
    ) -> Result<Vec<KeptEvent>, Failure> {
        Ok(kept)
    }
}

/// The taking of a name out of the commentaries and notes an administrator chose
/// (`application/operations/tournaments/anonymising/anonymise_players.feature`), as the writing of
/// an anonymised player's tournament is rewritten, on the connection `unit_of_work` gives the
/// request being served, so that it is done in the command's transaction.
#[derive(Debug)]
pub struct WritingAnonymising {
    rewriting: PlayerEventAnonymising,
    unit_of_work: Arc<UnitOfWork>,
}

impl WritingAnonymising {
    /// Taking names out on the connection `unit_of_work` gives the request being served.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self {
            rewriting: PlayerEventAnonymising::new(Arc::clone(&unit_of_work)),
            unit_of_work,
        }
    }

    // Whether a stream `id` begins with `begun`.
    async fn begun(&self, id: &str, begun: &str) -> Result<bool, Failure> {
        let found: Option<i32> =
            sqlx::query_scalar("select version from events where stream_id = $1 and name = $2")
                .bind(id)
                .bind(begun)
                .fetch_optional(self.unit_of_work.connection()?.get())
                .await?;
        Ok(found.is_some())
    }
}

#[async_trait]
impl TakesNameOutOfWriting for WritingAnonymising {
    async fn has_commentary(&self, id: &CommentaryId) -> Result<bool, Failure> {
        self.begun(id.value(), COMMENTARY_STARTED).await
    }

    async fn has_note(&self, id: &ManagerNoteId) -> Result<bool, Failure> {
        self.begun(id.value(), NOTE_ADDED).await
    }

    // Each tournament's writing chosen rewritten together, so that what is rewritten in one is kept
    // apart from the rest of that tournament's.
    async fn take_out(
        &self,
        commentaries: &[CommentaryId],
        notes: &[ManagerNoteId],
        name: &str,
        becomes: &str,
    ) -> Result<(), Failure> {
        let streams: Vec<String> = commentaries
            .iter()
            .map(|id| id.value().to_owned())
            .chain(notes.iter().map(|id| id.value().to_owned()))
            .collect();
        let rows: Vec<(String, String)> = sqlx::query_as(
            "select stream_id, data->>'tournamentId' from events
              where stream_id = any($1) and name in ('commentary-started', 'manager-note-added')
              order by id",
        )
        .bind(&streams)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let mut tournaments: Vec<(String, Vec<String>)> = Vec::new();
        for (stream, tournament) in rows {
            match tournaments.iter_mut().find(|(each, _)| *each == tournament) {
                Some((_, chosen)) => chosen.push(stream),
                None => tournaments.push((tournament, vec![stream])),
            }
        }
        let names = [(name.to_owned(), becomes.to_owned())];
        for (tournament, chosen) in &tournaments {
            self.rewriting
                .rewrite_writing_of(tournament, &names, Some(chosen))
                .await?;
        }
        Ok(())
    }
}
