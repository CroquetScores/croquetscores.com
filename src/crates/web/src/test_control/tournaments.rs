//! Tournaments, as the test control makes and changes them, by the commands the site's own pages
//! send: the tournament, its teams and players, the parts accounts have in it, and what it holds.

use axum::response::IntoResponse;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use axum::routing::post;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::its_people::add_manager::AddManager;
use croquetscores_application::operations::tournaments::its_players::add_player::{AddPlayer, PlayerRequest};
use croquetscores_application::operations::tournaments::its_people::add_scorer::AddScorer;
use croquetscores_application::operations::tournaments::its_teams::add_team::{AddTeam, TeamRequest};
use croquetscores_application::operations::tournaments::its_teams::add_team_player::{
    AddTeamPlayer, TeamPlayerRequest,
};
use croquetscores_application::operations::tournaments::anonymising::anonymise_players::{
    AnonymisePlayers, ChosenPlayer,
};
use croquetscores_application::operations::tournaments::its_players::archive_player::ArchivePlayer;
use croquetscores_application::operations::tournaments::its_teams::archive_team::ArchiveTeam;
use croquetscores_application::operations::tournaments::itself::archive_tournament::ArchiveTournament;
use croquetscores_application::operations::tournaments::its_players::change_player_world_ranking_name::ChangePlayerWorldRankingName;
use croquetscores_application::operations::tournaments::itself::create_tournament::CreateTournament;
use croquetscores_application::operations::tournaments::itself::restore_tournament::RestoreTournament;
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentRequest;
use croquetscores_application::operations::tournaments::its_players::update_player::UpdatePlayer;
use croquetscores_application::operations::tournaments::its_teams::update_team::UpdateTeam;
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournament;
use croquetscores_domain::refused::Refused;
use serde_json::Value;

use super::PREFIX;
use super::accounts::AccountsToControl;
use super::accounts::WEBSITE;
use super::answering::{
    asked_in, body_of, made_as, manager_named, needed, not_carried_out, stamped, wrong_request,
};
use super::clock::SettableClock;
use super::competitions::{add_a_block, add_a_knockout, add_a_swiss, restore_a_competition};
use super::notes::tournament_tests_and_notes;
use crate::requests::requested_at::{Clock, moment_of};
use crate::serving::errors::Failed;

/// What the control says what a tournament holds by.
#[async_trait]
pub trait TournamentsToControl: Send + Sync + 'static {
    /// What the tournament whose id is `id` holds, as plain data, or where `name` is given the one
    /// called that, which a scenario that made it through a page knows only by its name; nothing
    /// where there is no such tournament.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the tournaments.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn kept_of(&self, id: &str, name: Option<&str>) -> Result<Option<Value>, Failure>;

    /// What the competition whose id is `id` holds, its players and its games, as plain data;
    /// nothing where there is no such competition.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the competitions.
    async fn competition_of(&self, id: &str) -> Result<Option<Value>, Failure>;

    /// The notes of the tournament whose id is `id`, none of them deleted, each as plain data,
    /// the most recently written first; none where there is no such tournament.
    ///
    /// # Errors
    ///
    /// The failure of whatever keeps the notes.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn notes_of(&self, id: &str) -> Result<Vec<Value>, Failure>;
}

// A tournament, made as the site's own form makes one, for the account `{"manager": "…"}` names,
// as `{"tournament": {…}}` says it in the form's own words (`tournament_said`), on the website
// `"website"` names by its host. Answered with what the site made, as `{"id": "…", "address":
// "…"}`, so that a scenario can name it afterwards and find it where it is. The manager is found
// first, so that a body that says neither is refused for the manager.
//
// Stamped with the moment the site believes it is, and not the machine's, as a page's command is
// stamped, since nothing it makes is held to a link made by the machine's clock, as an account's
// confirming is.
//
// Made on the website accounts are made on where the body names none; a website said as
// something other than text is taken as not said, as it is there. A host that is no website's
// is refused by the command's own rules. Made at the moment `"at"` names, where it names one
// (`stamped`).
pub(super) async fn make_a_tournament(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let manager = match manager_named(accounts.as_ref(), &said).await {
        Ok(manager) => manager,
        Err(failure) => return not_carried_out(failure),
    };
    let Some(asked) = tournament_said(&said) else {
        return wrong_request("A tournament is needed.");
    };
    let website = said
        .get("website")
        .and_then(Value::as_str)
        .unwrap_or(WEBSITE);
    let at = match stamped(&said, &clock) {
        Ok(at) => at,
        Err(failure) => return not_carried_out(failure),
    };
    let made = mediator
        .send(CreateTournament::new(manager, website, asked, at))
        .await;
    match made {
        Ok(created) => made_as(&serde_json::json!({
            "id": created.id.value(),
            "address": created.address.to_string(),
        })),
        Err(failure) => not_carried_out(failure),
    }
}

// A tournament, changed as the site's own form changes one, to be everything `{"tournament":
// {…}}` says, in the words it is made with (`tournament_said`): the tournament `{"id": "…"}`
// names, by the account `"manager"` names. Answered with nothing, and stamped as a tournament is
// made, at the moment `"at"` names where it names one. Its website is not among what is said,
// since a tournament keeps the one it was made on.
pub(super) async fn update_a_tournament(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let updated = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let id = needed(&said, "id", "A tournament")?;
        let asked = tournament_said(&said).ok_or_else(|| {
            Box::new(Refused::new(
                "TestControl.NotWritable",
                "A tournament is needed.",
            )) as Failure
        })?;
        mediator
            .send(UpdateTournament::new(
                manager,
                id,
                asked,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match updated.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A team added to the tournament `{"tournament": "…"}` names by its id, as `{"team": {…}}` says it
// in the dialog's own words: its `name` and `shortName`, and where it is said the `flag` it flies,
// by the account `"manager"` names. Answered with its id, as `{"id": "…"}`, and stamped as a
// tournament is made. The moment `"at"` names, which that control also reads, is read by no
// scenario converted yet, so it comes with the rules that say it, as a tournament's does.
pub(super) async fn add_a_team(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let tournament = needed(&said, "tournament", "A tournament")?;
        let team = said.get("team").unwrap_or(&Value::Null);
        let text = |name: &str| team.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(AddTeam::new(
                manager,
                tournament,
                TeamRequest {
                    name: text("name").unwrap_or_default(),
                    short_name: text("shortName").unwrap_or_default(),
                    flag: text("flag"),
                },
                moment_of(&clock()),
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A player added to the team `{"team": "…"}` names of the tournament `"tournament"` names, each by
// its id, as `{"player": {…}}` says them in the dialog's own words: their `name`, and where it is
// said their `worldRankingName`, by the account `"manager"` names. Answered with their id, as
// `{"id": "…"}`, and stamped, as a team is added.
pub(super) async fn add_a_team_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, team) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "team", "A team")?,
        );
        let player = said.get("player").unwrap_or(&Value::Null);
        let text = |name: &str| player.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(AddTeamPlayer::new(
                manager,
                tournament,
                team,
                TeamPlayerRequest {
                    name: text("name").unwrap_or_default(),
                    world_ranking_name: text("worldRankingName"),
                    world_ranking_player_id: text("worldRankingPlayerId"),
                },
                moment_of(&clock()),
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// Which of the two a call gives, since making a manager and making a scorer are said alike and
// differ only in the command sent, so one route's handler serves both.
#[derive(Clone, Copy)]
pub(super) enum Part {
    Manager,
    Scorer,
}

// Somebody made a manager or a scorer of the tournament `"tournament"` names, by the email address
// `"emailAddress"` says, as the website's page for a tournament's people asks it, by the account
// `"manager"` names. Answered with nothing, and stamped as a tournament is made. The moment `"at"`
// names, which that control also reads, is read by no scenario converted yet, so it comes with the
// rules that say it, as a tournament's does.
pub(super) async fn give_a_part(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    part: Part,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let given = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, email_address) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "emailAddress", "An email address")?,
        );
        let at = moment_of(&clock());
        match part {
            Part::Manager => {
                mediator
                    .send(AddManager::new(manager, tournament, email_address, at))
                    .await
            }
            Part::Scorer => {
                mediator
                    .send(AddScorer::new(manager, tournament, email_address, at))
                    .await
            }
        }
    };
    match given.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A team changed, as the site's own dialog changes one: the team `"team"` names by its id, of the
// tournament `"tournament"` names, to what `{"details": {…}}` says it is in the dialog's own words,
// its `name`, `shortName` and where it is said its `flag`, by the account `"manager"` names.
// Answered with nothing, and stamped as a tournament is changed, at the moment `"at"` names where
// it names one.
pub(super) async fn change_a_team(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, team) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "team", "A team")?,
        );
        let details = said.get("details").unwrap_or(&Value::Null);
        let text = |name: &str| details.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(UpdateTeam::new(
                manager,
                tournament,
                team,
                TeamRequest {
                    name: text("name").unwrap_or_default(),
                    short_name: text("shortName").unwrap_or_default(),
                    flag: text("flag"),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A team archived, as the site's own tab archives one: the team `"team"` names by its id, of the
// tournament `"tournament"` names, by the account `"manager"` names. Answered with nothing, and
// stamped as a tournament is made.
pub(super) async fn archive_a_team(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let archived = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, team) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "team", "A team")?,
        );
        mediator
            .send(ArchiveTeam::new(
                manager,
                tournament,
                team,
                moment_of(&clock()),
            ))
            .await
    };
    match archived.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What `{"tournament": {…}}` says a tournament is, in the form's own words: its `name`, `starts`,
// `finishes`, `format`, `sport`, `country`, and where they are said its `region`, `subtitle`,
// `levelTestsDrawn`, `national` and `international`; or nothing, where it says no tournament. A
// field said as something other than text is taken as not said, and refused by the command's own
// rules where they ask for it.
fn tournament_said(said: &Value) -> Option<TournamentRequest> {
    let tournament = said.get("tournament").filter(|told| told.is_object())?;
    let text = |name: &str| {
        tournament
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let text_if_said = |name: &str| {
        tournament
            .get(name)
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let yes_or_no = |name: &str| tournament.get(name).and_then(Value::as_bool);
    Some(TournamentRequest {
        name: text("name"),
        starts: text("starts"),
        finishes: text("finishes"),
        format: text("format"),
        sport: text("sport"),
        country: text("country"),
        region: text_if_said("region"),
        subtitle: text_if_said("subtitle"),
        level_tests_drawn: yes_or_no("levelTestsDrawn"),
        national: yes_or_no("national"),
        international: yes_or_no("international"),
    })
}

// What a tournament holds, made and changed by the routes beneath: archiving the tournament; its
// players, blocks, Swisses, knockouts, tests and managers' notes, and editing and deleting a note;
// archiving a player, changing their world ranking name and anonymising them, archiving and
// restoring a competition; the players entered in a block; and its games, each sent as the account
// `"manager"` names, as the site's own dialogs send them, and stamped at the moment `"at"` names,
// as a tournament is made (`stamped`), since which note is the newest is read.
pub(super) fn tournament_contents(
    mediator: &Arc<Mediator>,
    accounts: &Arc<dyn AccountsToControl>,
    clock: &SettableClock,
) -> Router {
    // Each route is given the control's own of what it sends with, so that one route's call holds
    // nothing another's waits on.
    let with = || (Arc::clone(mediator), Arc::clone(accounts), clock.clock());
    let (archive, player, block) = (with(), with(), with());
    let (swiss, knockout, restore) = (with(), with(), with());
    let (restored, renamed, player_updated) = (with(), with(), with());
    let anonymised = with();
    Router::new()
        .route(
            &format!("{PREFIX}/tournaments/players/anonymise"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = anonymised.clone();
                anonymise_players(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/players/update"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player_updated.clone();
                change_a_player(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/players/world-ranking-name"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = renamed.clone();
                change_a_world_ranking_name(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/competitions/restore"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = restored.clone();
                restore_a_competition(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/archive"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = archive.clone();
                archive_a_tournament(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/restore"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = restore.clone();
                restore_a_tournament(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/players"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player.clone();
                add_a_player(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/blocks"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = block.clone();
                add_a_block(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/swisses"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = swiss.clone();
                add_a_swiss(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/tournaments/knockouts"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = knockout.clone();
                add_a_knockout(mediator, accounts, clock, request)
            }),
        )
        .merge(tournament_tests_and_notes(mediator, accounts, clock))
}

// A tournament archived, as its manager archives it: the tournament `{"id": "…"}` names, by the
// account `"manager"` names. Answered with nothing.
async fn archive_a_tournament(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let archived = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let id = needed(&said, "id", "A tournament")?;
        mediator
            .send(ArchiveTournament::new(manager, id, stamped(&said, &clock)?))
            .await
    };
    match archived.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// The tournaments' own players `"players"` names, each its `"tournament"` and its `"player"`,
// anonymised together, as the account `"manager"` names, an administrator, with the comment
// `"comment"`, at the moment `"at"` names, so that an anonymising done before is there to be listed
// (`anonymise_player.feature`).
async fn anonymise_players(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let anonymised = async {
        let administrator = manager_named(accounts.as_ref(), &said).await?;
        let chosen = said
            .get("players")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, Clone::clone)
            .iter()
            .map(|player| {
                Ok(ChosenPlayer {
                    tournament: needed(player, "tournament", "A tournament")?.to_owned(),
                    team: None,
                    player: needed(player, "player", "A player")?.to_owned(),
                    side: None,
                })
            })
            .collect::<Result<Vec<_>, Failure>>()?;
        mediator
            .send(AnonymisePlayers::new(
                administrator,
                chosen,
                needed(&said, "comment", "A comment")?,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match anonymised.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A player archived, as the players tab archives one: the player `{"player": "…"}` names by
// their id, of the tournament `{"tournament": "…"}` names, by the account `"manager"` names.
// Answered with nothing.
pub(super) async fn archive_a_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let archived = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, player) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "player", "A player")?,
        );
        mediator
            .send(ArchivePlayer::new(
                manager,
                tournament,
                player,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match archived.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A tournament archived restored, as its manager restores it: the tournament `{"id": "…"}` names,
// by the account `"manager"` names. Answered with nothing.
async fn restore_a_tournament(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let restored = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let id = needed(&said, "id", "A tournament")?;
        mediator
            .send(RestoreTournament::new(manager, id, stamped(&said, &clock)?))
            .await
    };
    match restored.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A player's world ranking name changed, as the player dialog changes it alone: to the name
// `{"name": "…"}` gives, of the player `{"player": "…"}` names, of the tournament
// `{"tournament": "…"}` names, by the account `"manager"` names. Answered with nothing.
async fn change_a_world_ranking_name(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, player, name) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "player", "A player")?,
            needed(&said, "name", "A name")?,
        );
        mediator
            .send(ChangePlayerWorldRankingName::new(
                manager,
                tournament,
                player,
                name,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A player added to the tournament `{"tournament": "…"}` names by its id, who is not yet in any
// competition, as `{"player": {…}}` says them in the dialog's own words: their `name`, and where
// they are said their `representing`, `handicap`, `flag` and `worldRankingName`. Answered with
// their id, as `{"id": "…"}`.
async fn add_a_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let tournament = needed(&said, "tournament", "A tournament")?;
        let player = said.get("player").unwrap_or(&Value::Null);
        let text = |name: &str| player.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(AddPlayer::new(
                manager,
                tournament,
                PlayerRequest {
                    name: text("name").unwrap_or_default(),
                    representing: text("representing"),
                    handicap: text("handicap"),
                    flag: text("flag"),
                    world_ranking_name: text("worldRankingName"),
                    world_ranking_player_id: text("worldRankingPlayerId"),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A player of the tournament `"tournament"` names by its id corrected, as the site's own dialog
// corrects one: the player `"player"` names by their id, said again as `"details"` says, every
// field of them, since a correction says everything. Answered with nothing.
async fn change_a_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, player) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "player", "A player")?,
        );
        let details = said.get("details").unwrap_or(&Value::Null);
        let text = |name: &str| details.get(name).and_then(Value::as_str).map(str::to_owned);
        mediator
            .send(UpdatePlayer::new(
                manager,
                tournament,
                player,
                PlayerRequest {
                    name: text("name").unwrap_or_default(),
                    representing: text("representing"),
                    handicap: text("handicap"),
                    flag: text("flag"),
                    world_ranking_name: text("worldRankingName"),
                    world_ranking_player_id: text("worldRankingPlayerId"),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// Whether what the site keeps of its sessions holds the cookie `?cookie=…` as it is, as `{"holds":
// true}` or `{"holds": false}`, which ought always to be the second: the site keeps a hash of it,
// so that what is kept is not what is sent. A failure to read the sessions is a failure. What the
// tournament `?id=…` names holds, or where no id is given the one `?name=…` names, as plain data;
// refused as `TestControl.NoTournament` where there is no such tournament. A failure to read it is
// a failure.
pub(super) async fn what_a_tournament_holds(
    kept: Arc<dyn TournamentsToControl>,
    request: Request,
) -> Response {
    let (id, name) = (asked_in(&request, "id"), asked_in(&request, "name"));
    let name = (id.is_empty() && !name.is_empty()).then_some(name.as_str());
    match kept.kept_of(&id, name).await {
        Ok(Some(plain)) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            plain.to_string(),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            serde_json::json!({ "code": "TestControl.NoTournament" }).to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}
