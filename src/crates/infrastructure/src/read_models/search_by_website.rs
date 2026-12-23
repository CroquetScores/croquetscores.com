//! The names a search of a website finds, kept in step with every append, so that a search finds
//! them without replaying every tournament there is (`read_models/search_by_website.feature`).
//!
//! A player is kept with their name as a search looks in it, and the person they are, which tells
//! one person's places in many tournaments from another's. The rest of each player is the
//! tournament's (`every_player`, over `tournament_contents.rs`). A tournament and a competition
//! are each kept with their name as a search looks in it and nothing else: the tournament itself
//! is held once for every read model (`tournaments.rs`), and so is which tournament a competition
//! is in and whether it is archived. A test is not searched for, so none is kept.
//!
//! It answers a search of a website (`search.feature`) from these joined to what the tournaments
//! hold, and what players represent, as the player dialog offers it
//! (`representing_matching.feature`).
//!
//! Each event is written so that writing it twice leaves what writing it once did.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::operations::tournaments::anonymising::players_to_anonymise::{
    FindsPlayersToAnonymise, PlayerToAnonymise, WritingKind, WritingToAnonymise,
};
use croquetscores_application::operations::tournaments::websites::searching::{
    CompetitionFound, Limited, PlayerFound, PlayerOfWebsiteFound, SearchByWebsite as Asked,
    TournamentFound, TournamentFoundByName, TournamentOfPlayer,
};
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_application::ports::tournaments::players_representing::PlayersRepresenting;
use croquetscores_domain::events::Event;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::{Slug, SlugError, folded_for_search, trim};
use croquetscores_domain::tournaments::anonymised_player::{anonymised_name_of, writes_out};
use croquetscores_domain::tournaments::value_objects::pair_name::pair_members;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::database::unit_of_work::UnitOfWork;
use crate::events::player_event_anonymising::WRITING_REWRITTEN;
use crate::postgres::world_ranking_players::literally;

/// The read model.
pub struct SearchByWebsite {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for SearchByWebsite {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SearchByWebsite")
            .finish_non_exhaustive()
    }
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_str(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

// A name with no letter or digit makes no address. A slug that reading back refuses is a fault in
// the site, and is not passed over as none.
fn slug_of(name: &str) -> Result<Option<String>, Failure> {
    match Slug::from_name(name) {
        Ok(slug) => Ok(Some(slug.as_str().to_owned())),
        Err(SlugError::Empty) => Ok(None),
        Err(SlugError::Malformed) => Err(format!(
            "The address made of {name:?} is not one that reading it back accepts."
        )
        .into()),
    }
}

// What makes two players one person is the address their world ranking name makes, as a
// tournament's players are told apart by theirs. A name that makes none, as one of nothing but
// punctuation, is the player's own name's address instead, which every player's name can make.
//
// A doubles pair is a player like any other, written with whichever of its two first, so "Sam &
// Alex" and "Alex & Sam" would be two people by their names. The pair's address is made of the two
// players' addresses in alphabetical order, so that it is the same whichever way round it was
// written, with two hyphens between them. A slug never has two hyphens together, so no player's
// address can be a pair's.
//
// The order compares UTF-16 code units, as it always has, so that the one person of a pair
// whose letters lie on either side of the surrogates is the one it always was.
fn person_of(world_ranking_name: &str, name: &str) -> Result<String, Failure> {
    let known = if slug_of(world_ranking_name)?.is_some() {
        world_ranking_name
    } else {
        name
    };
    if let Some((first, second)) = pair_members(known)
        && let (Some(first), Some(second)) = (slug_of(&first)?, slug_of(&second)?)
    {
        let mut members = [first, second];
        members.sort_by(|one, other| one.encode_utf16().cmp(other.encode_utf16()));
        return Ok(members.join("--"));
    }
    slug_of(known)?.ok_or_else(|| format!("No address can be made of the player {name:?}.").into())
}

// Each word as a pattern that finds it anywhere in a name. A folded word is only letters and
// digits, so nothing in it is a wildcard.
fn patterns(words: &[String]) -> Vec<String> {
    words.iter().map(|word| format!("%{word}%")).collect()
}

// The words as they were typed, folded and one space apart, which a name that is a reader's first
// choice begins with. What orders the names that are found before the limit is applied, so that
// one is never cut for being late in the alphabet when it is the one asked for.
fn beginning(words: &[String]) -> String {
    words.join(" ")
}

// One more than is wanted is asked for, which is how it is known there were more: the one over is
// not answered.
fn one_over(most: usize) -> i64 {
    i64::try_from(most).map_or(i64::MAX, |most| most.saturating_add(1))
}

fn limited<T>(mut found: Vec<T>, most: usize) -> Limited<T> {
    let more = found.len() > most;
    found.truncate(most);
    Limited { found, more }
}

const TOURNAMENT_NAME_KEPT: &str = "insert into search_by_website_tournament_names
       (tournament_id, folded_name, changed_at)
     values ($1, $2, least(to_timestamp($3 / 1000.0), now()))
     on conflict (tournament_id) do update
       set folded_name = excluded.folded_name, changed_at = excluded.changed_at";
const TOURNAMENT_RENAMED: &str = "update search_by_website_tournament_names
        set folded_name = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
      where tournament_id = $1";
const COMPETITION_NAME_KEPT: &str = "insert into search_by_website_competitions
       (competition_id, folded_name, changed_at)
     values ($1, $2, least(to_timestamp($3 / 1000.0), now()))
     on conflict (competition_id) do update
       set folded_name = excluded.folded_name, changed_at = excluded.changed_at";
const COMPETITION_RENAMED: &str = "update search_by_website_competitions
        set folded_name = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
      where competition_id = $1";

impl SearchByWebsite {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    /// Empties its tables, so that every stream can be handed to it again.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    pub async fn clear(&self) -> Result<(), Failure> {
        self.unit_of_work
            .write(
                "truncate search_by_website_tournament_names, search_by_website_competitions,
                      search_by_website_players",
                &[],
            )
            .await?;
        Ok(())
    }

    /// Makes the rows of the stream `stream` again from `events`, its events in the order they
    /// were kept. Nothing one stream writes depends on another's having been written first.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        self.project_events(stream, events).await
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    async fn project_events(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        for event in events {
            match event {
                // A tournament's stream is the tournament, so its events need not say which it is.
                Event::TournamentCreated(created) => {
                    self.name_kept(
                        TOURNAMENT_NAME_KEPT,
                        stream,
                        &created.name,
                        &created.occurred_at,
                    )
                    .await?;
                }
                Event::TournamentUpdated(updated) => {
                    self.name_kept(
                        TOURNAMENT_RENAMED,
                        stream,
                        &updated.name,
                        &updated.occurred_at,
                    )
                    .await?;
                }
                Event::BlockAdded(added) => {
                    self.name_kept(
                        COMPETITION_NAME_KEPT,
                        &added.competition_id,
                        &added.name,
                        &added.occurred_at,
                    )
                    .await?;
                }
                Event::KnockoutAdded(added) => {
                    self.name_kept(
                        COMPETITION_NAME_KEPT,
                        &added.competition_id,
                        &added.name,
                        &added.occurred_at,
                    )
                    .await?;
                }
                Event::SwissAdded(added) => {
                    self.name_kept(
                        COMPETITION_NAME_KEPT,
                        &added.competition_id,
                        &added.name,
                        &added.occurred_at,
                    )
                    .await?;
                }
                Event::BlockUpdated(updated) => {
                    self.name_kept(
                        COMPETITION_RENAMED,
                        &updated.competition_id,
                        &updated.name,
                        &updated.occurred_at,
                    )
                    .await?;
                }
                Event::KnockoutUpdated(updated) => {
                    self.name_kept(
                        COMPETITION_RENAMED,
                        &updated.competition_id,
                        &updated.name,
                        &updated.occurred_at,
                    )
                    .await?;
                }
                Event::SwissUpdated(updated) => {
                    self.name_kept(
                        COMPETITION_RENAMED,
                        &updated.competition_id,
                        &updated.name,
                        &updated.occurred_at,
                    )
                    .await?;
                }
                Event::CompetitionMadeBlock(made) => {
                    self.name_kept(
                        COMPETITION_RENAMED,
                        &made.competition_id,
                        &made.name,
                        &made.occurred_at,
                    )
                    .await?;
                }
                Event::CompetitionMadeKnockout(made) => {
                    self.name_kept(
                        COMPETITION_RENAMED,
                        &made.competition_id,
                        &made.name,
                        &made.occurred_at,
                    )
                    .await?;
                }
                Event::CompetitionMadeSwiss(made) => {
                    self.name_kept(
                        COMPETITION_RENAMED,
                        &made.competition_id,
                        &made.name,
                        &made.occurred_at,
                    )
                    .await?;
                }
                // Archiving renames the competition so that its name can be used again, and it
                // keeps the new name when it is restored. Not found while it is archived, but
                // found by this name after. A test is renamed so too and has no row to rename.
                Event::CompetitionArchived(archived) => {
                    if let Some(name) = &archived.name {
                        self.name_kept(
                            COMPETITION_RENAMED,
                            &archived.competition_id,
                            name,
                            &archived.occurred_at,
                        )
                        .await?;
                    }
                }
                Event::TournamentPlayerAdded(added) => {
                    self.player_kept(
                        &added.player_id,
                        &added.name,
                        added.world_ranking_name.as_deref(),
                        &added.occurred_at,
                    )
                    .await?;
                }
                Event::TournamentPlayerUpdated(updated) => {
                    self.player_kept(
                        &updated.player_id,
                        &updated.name,
                        updated.world_ranking_name.as_deref(),
                        &updated.occurred_at,
                    )
                    .await?;
                }
                // The same update, whoever caused it (`follow_world_ranking_rename.feature`).
                Event::TournamentPlayerUpdatedV2(updated) => {
                    self.player_kept(
                        &updated.player_id,
                        &updated.name,
                        updated.world_ranking_name.as_deref(),
                        &updated.occurred_at,
                    )
                    .await?;
                }
                Event::TeamPlayerAdded(added) => {
                    self.player_kept(
                        &added.player_id,
                        &added.name,
                        added.world_ranking_name.as_deref(),
                        &added.occurred_at,
                    )
                    .await?;
                }
                Event::TeamPlayerUpdated(updated) => {
                    self.player_kept(
                        &updated.player_id,
                        &updated.name,
                        updated.world_ranking_name.as_deref(),
                        &updated.occurred_at,
                    )
                    .await?;
                }
                // The same update, whoever caused it (`follow_world_ranking_rename.feature`).
                Event::TeamPlayerUpdatedV2(updated) => {
                    self.player_kept(
                        &updated.player_id,
                        &updated.name,
                        updated.world_ranking_name.as_deref(),
                        &updated.occurred_at,
                    )
                    .await?;
                }
                // Found by the name an anonymised player is called, which is their name and their
                // world ranking name both, and so is no other player's person.
                // A pair with one side anonymised is found by the name the event holds, which
                // keeps the partner's.
                Event::TournamentPlayerAnonymised(anonymised) => {
                    let name = anonymised
                        .name
                        .clone()
                        .unwrap_or_else(|| anonymised_name_of(uuid_of(&anonymised.player_id)));
                    self.player_kept(
                        &anonymised.player_id,
                        &name,
                        Some(&name),
                        &anonymised.occurred_at,
                    )
                    .await?;
                }
                Event::TeamPlayerAnonymised(anonymised) => {
                    let name = anonymised_name_of(uuid_of(&anonymised.player_id));
                    self.player_kept(
                        &anonymised.player_id,
                        &name,
                        Some(&name),
                        &anonymised.occurred_at,
                    )
                    .await?;
                }
                // Whether the player is archived is the tournament's to say; what is the search's
                // is when the row last changed.
                Event::TournamentPlayerArchived(archived) => {
                    self.player_changed(&archived.player_id, &archived.occurred_at)
                        .await?;
                }
                Event::TournamentPlayerRestored(restored) => {
                    self.player_changed(&restored.player_id, &restored.occurred_at)
                        .await?;
                }
                Event::TeamPlayerArchived(archived) => {
                    self.player_changed(&archived.player_id, &archived.occurred_at)
                        .await?;
                }
                Event::TeamPlayerRestored(restored) => {
                    self.player_changed(&restored.player_id, &restored.occurred_at)
                        .await?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    // The name of the tournament or the competition `id`, folded, written by `statement`.
    async fn name_kept(
        &self,
        statement: &'static str,
        id: &str,
        name: &str,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .write(
                statement,
                &[
                    id.into(),
                    folded_for_search(name).into(),
                    millis_of(occurred_at)?.into(),
                ],
            )
            .await?;
        Ok(())
    }

    // Added and updated are one upsert, so that projecting either twice leaves what projecting it
    // once did. No moment is later than now, as a read model's moments never are, since an event can
    // say anything.
    async fn player_kept(
        &self,
        player: &str,
        name: &str,
        world_ranking_name: Option<&str>,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        // A blank one is none, as the domain reads it.
        let known = world_ranking_name
            .filter(|ranked| !trim(ranked).is_empty())
            .unwrap_or(name);
        self.unit_of_work
            .write(
                "insert into search_by_website_players (player_id, folded_name, person, changed_at)
             values ($1, $2, $3, least(to_timestamp($4 / 1000.0), now()))
             on conflict (player_id) do update
               set folded_name = excluded.folded_name,
                   person = excluded.person,
                   changed_at = excluded.changed_at",
                &[
                    player.into(),
                    folded_for_search(known).into(),
                    (person_of(known, name)?).into(),
                    millis_of(occurred_at)?.into(),
                ],
            )
            .await?;
        Ok(())
    }

    async fn player_changed(&self, player: &str, occurred_at: &str) -> Result<(), Failure> {
        self.unit_of_work
            .write(
                "update search_by_website_players
                set changed_at = least(to_timestamp($2 / 1000.0), now())
              where player_id = $1",
                &[player.into(), millis_of(occurred_at)?.into()],
            )
            .await?;
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for SearchByWebsite {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.project_events(stream, events).await
    }
}

type TournamentRow = (String, String, String, String, String, String, bool, bool);
type CompetitionRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
);

// A tournament a person is in. It begins with the player's world ranking name there, since the
// person's name is whichever tournament's comes first.
type TournamentOfPlayerRow = (String, String, String, String, String, String, bool, bool);

#[async_trait]
impl Asked for SearchByWebsite {
    /// The tournaments of `website` found by their names.
    async fn tournaments(
        &self,
        website: Website,
        words: &[String],
        most: usize,
    ) -> Result<Limited<TournamentFoundByName>, Failure> {
        let rows: Vec<TournamentRow> = sqlx::query_as(
            "select t.name, t.address, to_char(t.starts, 'YYYY-MM-DD'),
                    to_char(t.finishes, 'YYYY-MM-DD'), t.sport, t.country,
                    t.national, t.international
               from tournaments t
               join search_by_website_tournament_names n
                 on n.tournament_id = t.tournament_id
              where t.website = $1 and not t.archived
                and n.folded_name like all($2)
              order by starts_with(n.folded_name, $4) desc, n.folded_name, t.name,
                       t.tournament_id
              limit $3",
        )
        .bind(website.host())
        .bind(patterns(words))
        .bind(one_over(most))
        .bind(beginning(words))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let found = rows
            .into_iter()
            .map(
                |(name, address, starts, finishes, sport, country, national, international)| {
                    TournamentFoundByName {
                        tournament: TournamentFound {
                            name,
                            address,
                            starts,
                            finishes,
                            sport,
                            country,
                        },
                        national,
                        international,
                    }
                },
            )
            .collect();
        Ok(limited(found, most))
    }

    // Each person is the spelling of the tournament that started most recently, chosen before the
    // words are looked for in it, so that the name shown is the same whatever was typed.
    /// The players of `website` found by their world ranking names, each person once.
    async fn players(
        &self,
        website: Website,
        words: &[String],
        most: usize,
    ) -> Result<Limited<PlayerFound>, Failure> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "with shown as (
               select distinct on (p.person)
                      p.person, e.world_ranking_name as name, p.folded_name
                 from search_by_website_players p
                 join every_player e on e.player_id = p.player_id
                 join tournaments t on t.tournament_id = e.tournament_id
                 left join tournament_teams team on team.team_id = e.team_id
                where t.website = $1 and not t.archived and not e.archived
                  and not coalesce(team.archived, false)
                  -- Only the people with some spelling that has the words, which is no more
                  -- than the people the latest spelling can have them for, so that the one
                  -- pass is over them and not over everybody.
                  and p.person in (select person from search_by_website_players
                                    where folded_name like all($2))
                order by p.person, t.starts desc, t.tournament_id desc, p.player_id desc)
             select name, person
               from shown
              where folded_name like all($2)
              order by starts_with(folded_name, $4) desc, folded_name, name, person
              limit $3",
        )
        .bind(website.host())
        .bind(patterns(words))
        .bind(one_over(most))
        .bind(beginning(words))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let found = rows
            .into_iter()
            .map(|(name, person)| PlayerFound {
                name,
                address: format!("players/{person}"),
            })
            .collect();
        Ok(limited(found, most))
    }

    /// The competitions of `website` found by their names.
    async fn competitions(
        &self,
        website: Website,
        words: &[String],
        most: usize,
    ) -> Result<Limited<CompetitionFound>, Failure> {
        let rows: Vec<CompetitionRow> = sqlx::query_as(
            "select k.name, k.slug, t.name, t.address, to_char(t.starts, 'YYYY-MM-DD'),
                    to_char(t.finishes, 'YYYY-MM-DD'), t.sport, t.country
               from search_by_website_competitions c
               join competitions k on k.competition_id = c.competition_id
               join tournaments t on t.tournament_id = k.tournament_id
              where t.website = $1 and not t.archived and not k.archived
                and c.folded_name like all($2)
              order by starts_with(c.folded_name, $4) desc, c.folded_name, k.name,
                       c.competition_id
              limit $3",
        )
        .bind(website.host())
        .bind(patterns(words))
        .bind(one_over(most))
        .bind(beginning(words))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let found = rows
            .into_iter()
            .map(
                |(name, slug, tournament, address, starts, finishes, sport, country)| {
                    CompetitionFound {
                        name,
                        address: format!("{address}/competitions/{slug}"),
                        tournament: TournamentFound {
                            name: tournament,
                            address,
                            starts,
                            finishes,
                            sport,
                            country,
                        },
                    }
                },
            )
            .collect();
        Ok(limited(found, most))
    }

    // Names the tournament takes to be one name are one here, by the rule it takes them by (lower
    // case, then composed): each is counted under that key, and shown in the capitals more
    // competitions have it in (the one that sorts first where they have it as often). The names
    // used most come first, and those used as often in the alphabetical order of their keys, which
    // does not depend on the capitals that happen to win.
    /// What the competitions in use on `website` are called, each name once, the one most
    /// competitions have first and those had as often in alphabetical order, leaving out any name
    /// the tournament whose id is `tournament` already has.
    async fn competition_names_of(
        &self,
        website: Website,
        tournament: &str,
    ) -> Result<Vec<String>, Failure> {
        let names: Vec<String> = sqlx::query_scalar(
            "with counted as (
               select normalize(lower(k.name), NFC) as key, k.name, count(*) as used
                 from search_by_website_competitions c
                 join competitions k on k.competition_id = c.competition_id
                 join tournaments t on t.tournament_id = k.tournament_id
                where t.website = $1 and not t.archived and not k.archived
                  and normalize(lower(k.name), NFC) not in (
                    select normalize(lower(k2.name), NFC)
                      from search_by_website_competitions c2
                      join competitions k2 on k2.competition_id = c2.competition_id
                     where k2.tournament_id = $2 and not k2.archived)
                group by 1, k.name)
             select (array_agg(name order by used desc, name))[1]
               from counted
              group by key
              order by sum(used) desc, key",
        )
        .bind(website.host())
        .bind(tournament)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(names)
    }

    // One row for each tournament. Where a tournament has the person twice, one of the two is
    // chosen by their ids, as a search chooses between them: always the same one, so that the page
    // does not change between two readings, though which of the two is not promised. The rows are
    // in the order the tournaments are answered in, so the first is of the one that started most
    // recently, whose spelling of the name is the person's.
    /// The person of `website` whose page is at `slug`, with each tournament that has them in use,
    /// or none where no tournament there does.
    async fn player(
        &self,
        website: Website,
        slug: &str,
    ) -> Result<Option<PlayerOfWebsiteFound>, Failure> {
        let rows: Vec<TournamentOfPlayerRow> = sqlx::query_as(
            "select distinct on (t.starts, t.tournament_id)
                    e.world_ranking_name, t.name, to_char(t.starts, 'YYYY-MM-DD'),
                    to_char(t.finishes, 'YYYY-MM-DD'), t.address, e.slug, t.national,
                    t.international
               from search_by_website_players p
               join every_player e on e.player_id = p.player_id
               join tournaments t on t.tournament_id = e.tournament_id
               left join tournament_teams team on team.team_id = e.team_id
              where t.website = $1 and p.person = $2 and not t.archived and not e.archived
                and not coalesce(team.archived, false)
              order by t.starts desc, t.tournament_id desc, p.player_id desc",
        )
        .bind(website.host())
        .bind(slug)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let Some(name) = rows.first().map(|row| row.0.clone()) else {
            return Ok(None);
        };
        let tournaments = rows
            .into_iter()
            .map(
                |(_, name, starts, finishes, address, slug, national, international)| {
                    TournamentOfPlayer {
                        name,
                        starts,
                        finishes,
                        player_address: format!("{address}/players/{slug}"),
                        address,
                        national,
                        international,
                    }
                },
            )
            .collect();
        Ok(Some(PlayerOfWebsiteFound { name, tournaments }))
    }
}

// What a player represents is the tournament's to keep, in `every_player`; what is the search's is
// the order the players were first kept in, which says which of two spellings that differ only in
// case was kept first.
#[async_trait]
impl PlayersRepresenting for SearchByWebsite {
    /// What players who are not archived represent in which `typed` begins a word, whatever its
    /// case, in alphabetical order, no more than `most` of them.
    async fn beginning(&self, typed: &str, most: usize) -> Result<Vec<String>, Failure> {
        let pattern = literally(typed);
        let found = sqlx::query_scalar(
            "select representing
               from (select distinct on (lower(e.representing)) e.representing
                       from search_by_website_players p
                       join every_player e on e.player_id = p.player_id
                      where not e.archived
                        and e.representing is not null
                        and (lower(e.representing) like lower($1) escape '\\'
                          or lower(e.representing) like lower($2) escape '\\'
                          or lower(e.representing) like lower($3) escape '\\')
                      order by lower(e.representing), p.kept) as once
              order by representing
              limit $4",
        )
        .bind(format!("{pattern}%"))
        .bind(format!("% {pattern}%"))
        .bind(format!("%-{pattern}%"))
        .bind(i64::try_from(most).unwrap_or(i64::MAX))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(found)
    }
}

// What the search keeps is each player's folded world ranking name and the person it makes; the
// rest is the tournament's, in its own tables.
type ToAnonymiseRow = (
    String,
    Option<String>,
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    bool,
);

// Every website, and what is archived as well, since a person's name is to come off wherever it is
// (`players_to_anonymise.feature`). Each tournament's player on their own, since nothing says that
// two of one name are one person; a person's together, the latest first.
#[async_trait]
impl FindsPlayersToAnonymise for SearchByWebsite {
    async fn players_to_anonymise(
        &self,
        words: &[String],
        most: usize,
    ) -> Result<Limited<PlayerToAnonymise>, Failure> {
        let rows: Vec<ToAnonymiseRow> = sqlx::query_as(
            "with every_named as (
               select player_id, tournament_id, null::text as team_id, name, world_ranking_name,
                      archived
                 from tournament_players
               union all
               select p.player_id, team.tournament_id, p.team_id, p.name, p.world_ranking_name,
                      p.archived or team.archived
                 from tournament_team_players p
                 join tournament_teams team on team.team_id = p.team_id)
             select e.tournament_id, e.team_id, e.player_id, e.name,
                    coalesce(e.world_ranking_name, e.name), t.name, t.website,
                    to_char(t.starts, 'YYYY-MM-DD'), team.name, e.archived or t.archived
               from search_by_website_players p
               join every_named e on e.player_id = p.player_id
               join tournaments t on t.tournament_id = e.tournament_id
               left join tournament_teams team on team.team_id = e.team_id
              where p.folded_name like all($1)
              order by p.folded_name, p.person, t.starts desc, t.tournament_id desc, e.player_id
              limit $2",
        )
        .bind(patterns(words))
        .bind(one_over(most))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let found = rows
            .into_iter()
            .map(
                |(
                    tournament_id,
                    team_id,
                    player_id,
                    name,
                    world_ranking_name,
                    tournament,
                    website,
                    starts,
                    team,
                    archived,
                )| PlayerToAnonymise {
                    tournament_id,
                    team_id,
                    player_id,
                    name,
                    world_ranking_name,
                    tournament,
                    website,
                    starts,
                    team,
                    archived,
                    // Which side of a pair the words found is the application's to say.
                    side: None,
                },
            )
            .collect();
        Ok(limited(found, most))
    }

    // Looked for in the events of every commentary and note, which keep what each said before it
    // was edited or deleted as well as what it says now: first by every word being somewhere in
    // what an event wrote, which the database can do, then by the name being written out whole,
    // which only the domain says.
    async fn writing_to_anonymise(
        &self,
        name: &str,
        most: usize,
    ) -> Result<Limited<WritingToAnonymise>, Failure> {
        let words: Vec<String> = name
            .split_whitespace()
            .map(|word| format!("%{}%", literally(word)))
            .collect();
        if words.is_empty() {
            return Ok(limited(Vec::new(), most));
        }
        let kinds: Vec<&str> = WRITING_REWRITTEN.iter().map(|(kind, _)| *kind).collect();
        let said: Vec<(String, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
            "select stream_id, data->>'title', data->>'text', data->>'description' from events
              where name = any($1)
                and concat_ws(' ', data->>'title', data->>'text', data->>'description') ilike all($2)",
        )
        .bind(&kinds)
        .bind(&words)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let mut streams: Vec<String> = Vec::new();
        for (stream, title, text, description) in said {
            let says = [title, text, description]
                .iter()
                .flatten()
                .any(|written| writes_out(written, name));
            if says && !streams.contains(&stream) {
                streams.push(stream);
            }
        }
        let rows: Vec<(String, String, String, String, String, String, String)> = sqlx::query_as(
            "select 'commentary', c.commentary_id, c.tournament_id, c.title, t.name, t.website,
                    to_char(t.starts, 'YYYY-MM-DD')
               from commentaries_by_tournament c
               join tournaments t on t.tournament_id = c.tournament_id
              where c.commentary_id = any($1)
             union all
             select 'note', n.note_id, n.tournament_id, n.title, t.name, t.website,
                    to_char(t.starts, 'YYYY-MM-DD')
               from manager_notes_by_tournament n
               join tournaments t on t.tournament_id = n.tournament_id
              where n.note_id = any($1)
              order by 7 desc, 5, 3, 4, 2",
        )
        .bind(&streams)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        let found = rows
            .into_iter()
            .map(
                |(kind, id, tournament_id, title, tournament, website, starts)| {
                    WritingToAnonymise {
                        kind: if kind == "note" {
                            WritingKind::Note
                        } else {
                            WritingKind::Commentary
                        },
                        id,
                        tournament_id,
                        title,
                        tournament,
                        website,
                        starts,
                    }
                },
            )
            .collect();
        Ok(limited(found, most))
    }
}
