//! A player's name rewritten out of their tournament's events as they are anonymised.
//!
//! A kept event is never changed, but for two exceptions, each made so that nothing of a person is
//! kept: forgetting an account (`account_event_sealing.rs`) and this. In the transaction that keeps
//! the event recording that a player was anonymised, the name, the slug and the world ranking name
//! in the events of the tournament that added and updated that player are rewritten to what an
//! anonymised player is called (`anonymised_player.rs` in the domain), the world ranking player
//! they were tied to is taken out, and nothing else of any event is changed (`player_event_anonymising.feature`). A tournament's events are not encrypted, so they
//! are rewritten as they are kept, as plain text.

use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::{
    anonymised_name_of, anonymised_slug_of,
};
use serde_json::Value;
use sqlx::Row;

use crate::event_registry::KeptEvent;
use crate::postgres_event_store::KeptEventSealing;
use crate::unit_of_work::UnitOfWork;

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
];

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

// A player being anonymised: the kinds of their events, their team where they are in one, and
// their id, as the event recording it wrote them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Anonymised {
    kinds: &'static [&'static str],
    team: Option<String>,
    player: String,
}

impl Anonymised {
    fn of(kept: &KeptEvent) -> Option<Self> {
        let (_, kinds) = ANONYMISING.iter().find(|(name, _)| *name == kept.name)?;
        Some(Self {
            kinds,
            team: text_of(&kept.data, "teamId").map(str::to_owned),
            player: text_of(&kept.data, "playerId")?.to_owned(),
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
            anonymised_name_of(uuid)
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
    // place, under the version it was kept as.
    async fn rewrite_kept(&self, stream: &str, anonymised: &Anonymised) -> Result<(), Failure> {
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
        for row in rows {
            let version: i32 = row.try_get("version")?;
            let name: String = row.try_get("name")?;
            let mut data: Value = row.try_get("data")?;
            if !anonymised.holds_the_name_in(&name, &data) || !anonymised.rewrite(&name, &mut data)
            {
                continue;
            }
            sqlx::query("update events set data = $3 where stream_id = $1 and version = $2")
                .bind(stream)
                .bind(version)
                .bind(&data)
                .execute(self.unit_of_work.connection()?.get())
                .await?;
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
            self.rewrite_kept(stream, player).await?;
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
