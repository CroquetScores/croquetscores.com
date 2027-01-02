//! The people of each website, each kept once with the name they are shown by, so that a search for
//! players reads a row to a person and no tournament (`read_models/people_by_website.feature`).
//!
//! It is not a projection of its own. `SearchByWebsite` calls it after every event that can change
//! who is on a website or what they are shown by, once it has written its own rows, since those and
//! the tournament's are what a person's row is worked out of. They are worked out once, at the end of
//! the transaction, and afresh from the rows as they are, so that doing it twice does what once did.

use std::collections::BTreeSet;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::events::Event;

use crate::database::unit_of_work::{AtTheEnd, UnitOfWork};

/// The one player, of a tournament or of a team, whose id is that of `p` in the statement this is
/// written into, unless they or their team are archived: nothing, or a row of their tournament's
/// id, their world ranking name and their slug.
///
/// Written out here and not read from `every_player`, which is the same two tables as one list.
/// Postgres cannot look one player up in a list one half of which is a join, and reads the whole
/// of it, every player of every tournament, to find them.
macro_rules! player_in_use {
    () => {
        "(select single.tournament_id, single.world_ranking_name, single.slug
            from tournament_players single
           where single.player_id = p.player_id and not single.archived
          union all
          select team.tournament_id, member.world_ranking_name, member.slug
            from tournament_team_players member
            join tournament_teams team on team.team_id = member.team_id
           where member.player_id = p.player_id and not member.archived and not team.archived)"
    };
}
pub(super) use player_in_use;

// The persons the players whose ids are given are kept as.
const PERSONS_OF_PLAYERS: &str =
    "select distinct person from search_by_website_players where player_id = any($1)";

// The persons of everybody in the tournament where the second value says so, and otherwise of
// everybody in those of its teams that are given.
const PERSONS_OF_TOURNAMENT: &str = "select distinct p.person
   from search_by_website_players p
  where p.player_id in (
          select player_id from tournament_players where $2 and tournament_id = $1
          union all
          select member.player_id
            from tournament_team_players member
            join tournament_teams team on team.team_id = member.team_id
           where team.tournament_id = $1 and ($2 or team.team_id = any($3)))";

// Held until the transaction is over, so that of two tournaments changing one person at once the
// second works their name out once the first is kept, and sees it. Taken in the order of the locks
// themselves, and once in a transaction, so that two changes to the same people never each wait on
// the other. A thousand or so locks are shared among everybody, since Postgres has room for only so
// many on the whole server, and a change to everybody in many tournaments would want more: two
// people who share one have their changes wait for each other, for as long as the end of one takes.
const PERSONS_HELD: &str = "select pg_advisory_xact_lock(hashtext('people_by_website'), held.key)
   from (select distinct hashtext(person) & 1023 as key
           from unnest($1::text[]) as person
          order by 1) held";

// A statement of its own after the locks are held, since a statement sees what was kept before it
// began, and one that took the locks would have begun before it had them. Each person is worked out
// on every website they are on. A row that comes out as it was is not written again.
const PERSONS_SHOWN: &str = concat!(
    "with shown as (
       select distinct on (t.website, p.person)
              t.website, p.person, e.world_ranking_name as name, p.folded_name
         from search_by_website_players p
        cross join lateral ",
    player_in_use!(),
    " e
         join tournaments t on t.tournament_id = e.tournament_id
        where p.person = any($1) and not t.archived
        order by t.website, p.person, t.starts desc, t.tournament_id desc, p.player_id desc),
     gone as (
       delete from people_by_website kept
        where kept.person = any($1)
          and not exists (select 1 from shown
                           where shown.website = kept.website and shown.person = kept.person))
     insert into people_by_website as kept (website, person, name, folded_name)
     select website, person, name, folded_name from shown
     on conflict (website, person) do update
       set name = excluded.name, folded_name = excluded.folded_name
     where (kept.name, kept.folded_name) is distinct from (excluded.name, excluded.folded_name)"
);

// Everybody of every website at once, into a table that is empty. All of both tables is wanted
// here, so they are read as one list.
const EVERYBODY_SHOWN: &str = "insert into people_by_website (website, person, name, folded_name)
     select distinct on (t.website, p.person)
            t.website, p.person, e.world_ranking_name, p.folded_name
       from search_by_website_players p
       join every_player e on e.player_id = p.player_id
       join tournaments t on t.tournament_id = e.tournament_id
       left join tournament_teams team on team.team_id = e.team_id
      where not t.archived and not e.archived and not coalesce(team.archived, false)
      order by t.website, p.person, t.starts desc, t.tournament_id desc, p.player_id desc";

/// Whose rows some events of a tournament may change.
#[derive(Debug, Default)]
pub(super) struct Touched {
    // Everybody in it, as when it is archived or moved to other days.
    everybody: bool,
    teams: Vec<String>,
    players: Vec<String>,
    // The persons those players were kept as before the events, who may be others after them.
    before: BTreeSet<String>,
}

impl Touched {
    // Whose rows `events` may change. A tournament being created has nobody in it yet, but its
    // events may be projected again when it has.
    fn by(events: &[Event]) -> Self {
        let mut touched = Self::default();
        for event in events {
            let player = match event {
                Event::TournamentCreated(_)
                | Event::TournamentUpdated(_)
                | Event::TournamentArchived(_)
                | Event::TournamentRestored(_) => {
                    touched.everybody = true;
                    continue;
                }
                Event::TeamArchived(archived) => {
                    touched.teams.push(archived.team_id.clone());
                    continue;
                }
                Event::TeamRestored(restored) => {
                    touched.teams.push(restored.team_id.clone());
                    continue;
                }
                Event::TournamentPlayerAdded(added) => &added.player_id,
                Event::TournamentPlayerUpdated(updated) => &updated.player_id,
                Event::TournamentPlayerUpdatedV2(updated) => &updated.player_id,
                Event::TournamentPlayerAnonymised(anonymised) => &anonymised.player_id,
                Event::TournamentPlayerArchived(archived) => &archived.player_id,
                Event::TournamentPlayerRestored(restored) => &restored.player_id,
                Event::TeamPlayerAdded(added) => &added.player_id,
                Event::TeamPlayerUpdated(updated) => &updated.player_id,
                Event::TeamPlayerUpdatedV2(updated) => &updated.player_id,
                Event::TeamPlayerAnonymised(anonymised) => &anonymised.player_id,
                Event::TeamPlayerArchived(archived) => &archived.player_id,
                Event::TeamPlayerRestored(restored) => &restored.player_id,
                _ => continue,
            };
            touched.players.push(player.clone());
        }
        touched
    }

    fn nobody(&self) -> bool {
        !self.everybody && self.teams.is_empty() && self.players.is_empty()
    }
}

// What is left to the end of a transaction: the rows of everybody the events in it touched. At the
// end, and not as each tournament is changed, since a transaction may change many, and one that
// held its people while it went on to the next could come to wait for another that waited for it.
struct WorkedOut {
    unit_of_work: Arc<UnitOfWork>,
}

#[async_trait]
impl AtTheEnd for WorkedOut {
    /// Works out again the rows of the persons `left`, on every website.
    async fn carry_out(&self, left: BTreeSet<String>) -> Result<(), Failure> {
        let persons: Vec<String> = left.into_iter().collect();
        let mut connection = self.unit_of_work.connection_after_sending().await?;
        for statement in [PERSONS_HELD, PERSONS_SHOWN] {
            sqlx::query(statement)
                .bind(&persons)
                .execute(connection.get())
                .await?;
        }
        Ok(())
    }
}

/// The people of each website.
pub(super) struct PeopleByWebsite {
    unit_of_work: Arc<UnitOfWork>,
    worked_out: Arc<dyn AtTheEnd>,
}

impl PeopleByWebsite {
    pub(super) fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self {
            worked_out: Arc::new(WorkedOut {
                unit_of_work: Arc::clone(&unit_of_work),
            }),
            unit_of_work,
        }
    }

    async fn persons_of(&self, players: &[String]) -> Result<Vec<String>, Failure> {
        if players.is_empty() {
            return Ok(Vec::new());
        }
        Ok(sqlx::query_scalar(PERSONS_OF_PLAYERS)
            .bind(players)
            .fetch_all(self.unit_of_work.connection_after_sending().await?.get())
            .await?)
    }

    /// Whose rows `events` may change, asked before the search's own rows are written for them:
    /// a player renamed is somebody else after it, and the person they were may now be shown by
    /// another tournament's name, or be nobody.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    pub(super) async fn touched_by(&self, events: &[Event]) -> Result<Touched, Failure> {
        let mut touched = Touched::by(events);
        touched.before = self
            .persons_of(&touched.players)
            .await?
            .into_iter()
            .collect();
        Ok(touched)
    }

    /// Has the rows of everybody `touched` by events of `tournament` worked out again at the end of
    /// the transaction, once the tournament's own rows and the search's have been written for them.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    pub(super) async fn work_out(&self, tournament: &str, touched: Touched) -> Result<(), Failure> {
        if touched.nobody() {
            return Ok(());
        }
        let Touched {
            everybody,
            teams,
            players,
            before: mut persons,
        } = touched;
        persons.extend(self.persons_of(&players).await?);
        if everybody || !teams.is_empty() {
            let of_them: Vec<String> = sqlx::query_scalar(PERSONS_OF_TOURNAMENT)
                .bind(tournament)
                .bind(everybody)
                .bind(&teams)
                .fetch_all(self.unit_of_work.connection_after_sending().await?.get())
                .await?;
            persons.extend(of_them);
        }
        if persons.is_empty() {
            return Ok(());
        }
        self.unit_of_work
            .leave_to_the_end(&self.worked_out, persons)
    }

    /// Works out everybody's row, once every stream has been handed over and the table has been
    /// emptied: once, and not after each stream, as it would be worked out for one person as many
    /// times as they have played.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    pub(super) async fn work_out_everybody(&self) -> Result<(), Failure> {
        sqlx::query(EVERYBODY_SHOWN)
            .execute(self.unit_of_work.connection_after_sending().await?.get())
            .await?;
        Ok(())
    }
}
