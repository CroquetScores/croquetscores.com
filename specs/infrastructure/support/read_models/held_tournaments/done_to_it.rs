//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! that do things to a tournament: create, rename, update, archive and restore it, project its
//! events again, and rebuild the read models from them.

use std::sync::Arc;

use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::orders::ORDER_STEP;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then, when};
use serde_json::json;

use super::{AT, HeldTournaments, MANAGER};

/// By the account for the address named, so that whoever a scenario says created a tournament
/// manages it; at the moment the scenario said, where it said one.
///
/// # Panics
///
/// Where nothing says what `name` is to be, where what it is to start on does not begin with a
/// year, where the moment the scenario said is not one an event can say, or where the scenario's
/// database cannot be made or the read models do not take the event, as `HeldTournaments::project`
/// says. Otherwise never in practice: only where `Event::from_stored` does, and it says why it does
/// not.
#[given(expr = "{string} is created by the account for {string}")]
#[when(expr = "{string} is created by the account for {string}")]
async fn is_created(world: &mut HeldTournaments, name: String, address: String) {
    let at = world.now.clone().unwrap_or_else(|| AT.to_owned());
    let mut said = world.the_to_be_of(&name).says(&at);
    said["website"] = json!(world.the_to_be_of(&name).website);
    said["createdBy"] = json!(world.account_for(&address).value());
    let event = Event::from_stored("tournament-created", &said).expect("an event");
    let id = TournamentId::mint();
    world.made.push((name, id.clone(), vec![event.clone()]));
    world.project(id.value().to_owned(), 1, vec![event]).await;
}

/// By the account for the address named, at `at`, so that when it was created is what the scenario
/// says whatever else it said.
///
/// # Panics
///
/// As creating it at the moment the scenario said does: where nothing says what `name` is to be, or
/// where `at` is not a moment an event can say.
#[given(expr = "{string} is created by the account for {string} at {string}")]
async fn is_created_at(world: &mut HeldTournaments, name: String, address: String, at: String) {
    let written = if at.contains('.') {
        at
    } else {
        at.replace('Z', ".000Z")
    };
    let said = world.now.replace(written);
    is_created(world, name, address).await;
    world.now = said;
}

/// Renames the tournament `name` to `renamed`, at the moment every change is made at unless a
/// scenario says when.
///
/// # Panics
///
/// Where nothing says what `name` is to be, where no tournament called `name` was created, or where
/// the update cannot be appended, as `renamed_at` says.
#[given(expr = "{string} is renamed {string}")]
#[when(expr = "{string} is renamed {string}")]
async fn is_renamed(world: &mut HeldTournaments, name: String, renamed: String) {
    renamed_at(world, &name, &renamed, AT).await;
}

/// Renames the tournament `name` to `renamed` at `at`.
///
/// # Panics
///
/// Where `at` is not a moment, where nothing says what `name` is to be, where no tournament called
/// `name` was created, or where the update cannot be appended, as `renamed_at` says.
#[given(expr = "{string} is renamed {string} at {string}")]
async fn is_renamed_at(world: &mut HeldTournaments, name: String, renamed: String, at: String) {
    renamed_at(world, &name, &renamed, &at).await;
}

/// The tournament `name` renamed `renamed` at `at`, and called by its new name from here on.
///
/// # Panics
///
/// Where `HeldTournaments::updated` does: `at` is not a moment, nothing says what `name` is to be,
/// or the update cannot be appended; or where no tournament called `name` was created.
async fn renamed_at(world: &mut HeldTournaments, name: &str, renamed: &str, at: &str) {
    world
        .updated(name, at, |to_be| renamed.clone_into(&mut to_be.name))
        .await;
    // Called by its new name from here on.
    let at = world
        .made
        .iter()
        .position(|(each, _, _)| *each == name)
        .expect("made");
    renamed.clone_into(&mut world.made[at].0);
    let to_be = world
        .to_be
        .iter_mut()
        .find(|(called, _)| *called == name)
        .expect("to be");
    renamed.clone_into(&mut to_be.0);
    // Its competitions are the renamed tournament's from here on too.
    for made in &mut world.competitions_made {
        if made.tournament == name {
            renamed.clone_into(&mut made.tournament);
        }
    }
}

/// Its finish moved along with it where the new start is after it, since a tournament cannot finish
/// before it starts, and what finish it has is not what these scenarios are about.
///
/// # Panics
///
/// Where nothing says what `name` is to be, where `day` does not begin with a year, or where the
/// update cannot be appended, as `updated_to_start_on` says.
#[given(expr = "{string} is updated to start on {string}")]
#[when(expr = "{string} is updated to start on {string}")]
async fn is_updated_to_start_on(world: &mut HeldTournaments, name: String, day: String) {
    updated_to_start_on(world, &name, &day, AT).await;
}

/// Updates the tournament `name` at `at` to start on `day`, and to finish then too where it
/// finished before.
///
/// # Panics
///
/// Where `at` is not a moment, where nothing says what `name` is to be, where `day` does not begin
/// with a year, or where the update cannot be appended, as `updated_to_start_on` says.
#[given(expr = "{string} is updated to start on {string} at {string}")]
async fn is_updated_to_start_on_at(
    world: &mut HeldTournaments,
    name: String,
    day: String,
    at: String,
) {
    updated_to_start_on(world, &name, &day, &at).await;
}

/// The tournament `name` updated at `at` to start on `day`, and to finish then too where it
/// finished before.
///
/// # Panics
///
/// As `HeldTournaments::updated` does: where `at` is not a moment, nothing says what `name` is to
/// be, `day` does not begin with a year, or the update cannot be appended.
async fn updated_to_start_on(world: &mut HeldTournaments, name: &str, day: &str, at: &str) {
    let starts = format!("{day}T00:00:00.000Z");
    world
        .updated(name, at, |to_be| {
            if to_be.finishes < starts {
                to_be.finishes.clone_from(&starts);
            }
            to_be.starts = starts;
        })
        .await;
}

/// Updates the tournament `name` to be played in the country `country`.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be played in the country {string}")]
async fn is_updated_to_be_played_in(world: &mut HeldTournaments, name: String, country: String) {
    world
        .updated(&name, AT, |to_be| to_be.country = country)
        .await;
}

/// Updates the tournament `name` to be for the sport `sport`.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be for the sport {string}")]
async fn is_updated_to_be_for(world: &mut HeldTournaments, name: String, sport: String) {
    world.updated(&name, AT, |to_be| to_be.sport = sport).await;
}

/// Updates the tournament `name` to be national, and not international.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be national")]
#[when(expr = "{string} is updated to be national")]
async fn is_updated_to_be_national(world: &mut HeldTournaments, name: String) {
    world
        .updated(&name, AT, |to_be| {
            (to_be.national, to_be.international) = (true, false);
        })
        .await;
}

/// Updates the tournament `name` to be international, and not national.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be international")]
#[when(expr = "{string} is updated to be international")]
async fn is_updated_to_be_international(world: &mut HeldTournaments, name: String) {
    world
        .updated(&name, AT, |to_be| {
            (to_be.national, to_be.international) = (false, true);
        })
        .await;
}

/// Everything it is to be but its website, which a tournament keeps as it was created, said again
/// as an update says it: what the scenario said it is to be since it was made.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is updated to be as it is to be")]
#[when(expr = "{string} is updated to be as it is to be")]
async fn is_updated_to_be_as_it_is_to_be(world: &mut HeldTournaments, name: String) {
    world.updated(&name, AT, |_| {}).await;
}

/// Updates the tournament `name` to be played by teams.
///
/// # Panics
///
/// Where nothing says what `name` is to be, or where the update cannot be appended, as
/// `HeldTournaments::updated` says.
#[given(expr = "{string} is played by teams")]
async fn is_played_by_teams(world: &mut HeldTournaments, name: String) {
    world.played_by_teams(&name).await;
}

impl HeldTournaments {
    /// The tournament `name` updated to be played by teams, which is where it can have a test.
    ///
    /// # Panics
    ///
    /// As `updated` does: where nothing says what `name` is to be, or the update cannot be
    /// appended.
    pub async fn played_by_teams(&mut self, name: &str) {
        self.updated(name, AT, |to_be| "Teams".clone_into(&mut to_be.format))
            .await;
    }
}

/// Archives the tournament `name`, as whoever created it.
///
/// # Panics
///
/// Where no tournament called `name` was created, where its first event names no account as its
/// creator, or where the event cannot be appended, as `HeldTournaments::append_to` says. Where
/// `HeldTournaments::creator_of` does, as it says.
#[given(expr = "{string} is archived")]
#[when(expr = "{string} is archived")]
async fn is_archived(world: &mut HeldTournaments, name: String) {
    let data = json!({"createdBy": world.creator_of(&name).value(), "occurredAt": AT});
    world.append_to(&name, "tournament-archived", &data).await;
}

/// Restores the tournament `name`, as whoever created it.
///
/// # Panics
///
/// Where no tournament called `name` was created, where its first event names no account as its
/// creator, or where the event cannot be appended, as `HeldTournaments::append_to` says. Where
/// `HeldTournaments::creator_of` does, as it says.
#[given(expr = "{string} is restored")]
#[when(expr = "{string} is restored")]
async fn is_restored(world: &mut HeldTournaments, name: String) {
    let data = json!({"createdBy": world.creator_of(&name).value(), "occurredAt": AT});
    world.append_to(&name, "tournament-restored", &data).await;
}

/// Every event of the one tournament the scenario made, from its first, as rebuilding would give
/// them.
///
/// # Panics
///
/// Where no tournament was made, or where the scenario's database cannot be made or the read models
/// do not take the events, as `HeldTournaments::project` says.
#[when(expr = "its events are projected again")]
async fn projected_again(world: &mut HeldTournaments) {
    let (_, id, events) = world
        .made
        .first()
        .cloned()
        .expect("No tournament was made.");
    world.project(id.value().to_owned(), 1, events).await;
}

/// A row no event of the scenario's made, as one left by a fault or by an event since refused would
/// be, which is what a rebuild is run to be rid of.
///
/// # Panics
///
/// Where the scenario's database cannot be made or does not take the row.
#[given(expr = "a tournament is held that no event says")]
async fn held_that_no_event_says(world: &mut HeldTournaments) {
    let standing = world.standing().await;
    sqlx::query(
        "insert into tournaments
           (tournament_id, website, name, starts, finishes, address, country, sport, changed_at,
            created_at)
         values ($1, 'croquetscores.com', 'Said By Nothing', '2026-10-03', '2026-10-03',
                 '2026/ac/said-by-nothing', 'au', 'ac', now(), now())",
    )
    .bind(TournamentId::mint().value())
    .execute(&standing.database.pool())
    .await
    .expect("held");
}

/// Every tournament's stream handed over again to each read model the scenario keeps, after its
/// tables are emptied, in one transaction as a rebuild runs: the tournaments first, since what is
/// in a tournament and what a search finds are written against them. The streams are the events the
/// scenario made and nothing else, which is what is meant by the events alone, with a stream for
/// each competition handed over before them where the scenario says the competitions' come first,
/// and after them otherwise where the scenario wrote to one.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `HeldTournaments::standing` says. How the
/// rebuild went is kept rather than panicked on. Otherwise never in practice: only where
/// `competitions_streams` or `TournamentContents::rebuild_from_stream` does, and each says why it
/// does not.
#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut HeldTournaments) {
    let mut made: Vec<(String, Vec<Event>)> = world
        .made
        .iter()
        .map(|(_, id, events)| (id.value().to_owned(), events.clone()))
        .collect();
    if world.competitions_first {
        let entered = competitions_streams(world);
        made.splice(0..0, entered);
    } else {
        made.extend(world.games.streams.iter().cloned());
    }
    let (keeping_contents, keeping_search) = (world.keeping_contents, world.keeping_search);
    let keeping_games = world.games.keeping;
    let keeping_parts = world.of_accounts.keeping;
    let keeping_addresses = world.keeping_addresses;
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let contents = Arc::clone(&standing.contents);
    let search = Arc::clone(&standing.search);
    let games = Arc::clone(&standing.games);
    let by_account = Arc::clone(&standing.by_account);
    let by_address = Arc::clone(&standing.by_address);
    let outcome = standing
        .unit_of_work
        .in_transaction(|| {
            // Its writes kept back and sent together, as a rebuild of the read models keeps
            // them (`read_models/rebuild.feature`).
            standing.unit_of_work.batching_writes(|| async {
                read_model.clear().await?;
                // Emptied before any stream is handed to anything, as a rebuild empties every read
                // model first: emptying the games forgets the standings noted to be made, which the
                // contents note as well.
                if keeping_games {
                    games.clear().await?;
                }
                for (stream, events) in &made {
                    read_model.rebuild_from_stream(stream, events).await?;
                }
                if keeping_contents {
                    contents.clear().await?;
                    for (stream, events) in &made {
                        contents.rebuild_from_stream(stream, events).await?;
                    }
                }
                if keeping_search {
                    search.clear().await?;
                    for (stream, events) in &made {
                        search.rebuild_from_stream(stream, events).await?;
                    }
                }
                if keeping_games {
                    for (stream, events) in &made {
                        games.rebuild_from_stream(stream, events).await?;
                    }
                }
                // What is left once every stream is handed over: the standings the contents and the
                // games each noted, made once by whichever is finished first.
                if keeping_contents {
                    contents.finish_rebuild().await?;
                }
                if keeping_games {
                    games.finish_rebuild().await?;
                }
                if keeping_search {
                    search.finish_rebuild().await?;
                }
                if keeping_parts {
                    by_account.clear().await?;
                    for (stream, events) in &made {
                        by_account.rebuild_from_stream(stream, events).await?;
                    }
                }
                if keeping_addresses {
                    by_address.clear().await?;
                    for (stream, events) in &made {
                        by_address.rebuild_from_stream(stream, events).await?;
                    }
                }
                Ok(())
            })
        })
        .await;
    world.rebuilt = Some(outcome.map_err(|failure| failure.to_string()));
}

#[given(expr = "the competitions' streams are to be rebuilt before the tournament's")]
fn competitions_first(world: &mut HeldTournaments) {
    world.competitions_first = true;
}

/// A stream of its own for each competition the scenario added, which is what a rebuild is handed
/// besides the tournaments' streams: the one the scenario wrote to, or one made here as a
/// competition has once a player is entered in it.
///
/// # Panics
///
/// Never in practice: the player entered is made of ids and a moment written as an event says them.
/// Nor where `Event::from_stored` does, and it says why it does not.
fn competitions_streams(world: &HeldTournaments) -> Vec<(String, Vec<Event>)> {
    world
        .competitions_made
        .iter()
        .map(|made| {
            if let Some(written) = world.games.streams.iter().find(|(id, _)| *id == made.id) {
                return written.clone();
            }
            let entered = json!({
                "createdBy": MANAGER,
                "occurredAt": AT,
                "playerId": format!("competition-player/{}", uuid::Uuid::new_v4()),
                "tournamentPlayerId": format!("tournament-player/{}", uuid::Uuid::new_v4()),
                "order": ORDER_STEP,
            });
            let event =
                Event::from_stored("competition-player-entered", &entered).expect("an event");
            (made.id.clone(), vec![event])
        })
        .collect()
}

/// Checks the last rebuild did not fail.
///
/// # Panics
///
/// Where nothing has been rebuilt, or where the rebuild failed.
#[then(expr = "it is rebuilt without failing")]
fn rebuilt_without_failing(world: &mut HeldTournaments) {
    assert_eq!(world.rebuilt, Some(Ok(())));
}
