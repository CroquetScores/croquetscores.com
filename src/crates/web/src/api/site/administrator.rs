//! What an administrator reads and sets through the website's own interface
//! (administrator.feature): every key that works, the server's log, read and pruned, the
//! tournaments played in countries the world rankings' lists do not name, and whether the site may
//! use its database; the accounts holding each role, a role given and a role taken away
//! (accounts.feature); a tournament judged, its notable status removed or, being a test,
//! deleted; the players a person asked to have their name taken off found and anonymised
//! (`administrator_actions.feature`); and the anonymisings done before read back
//! (`anonymisings_done.feature`).
//!
//! Each is the administrator's alone. That is the application's to decide for what is sent to the
//! mediator. The switch for database access is kept outside the database, so it is reached as the
//! site's own and not through the mediator, whose every request is in a transaction, and whether
//! the reader is an administrator is decided here, before it is touched.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post};
use croquetscores_application::database_access::{
    DatabaseAccess, DatabaseAccessRefused, DatabaseAccessState,
};
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::accounts_with_role::AccountsWithRole;
use croquetscores_application::operations::accounts::add_role::AddRole;
use croquetscores_application::operations::accounts::api_keys_of_every_account::ApiKeysOfEveryAccount;
use croquetscores_application::operations::accounts::remove_role::RemoveRole;
use croquetscores_application::operations::logs::log_entries::LogEntries;
use croquetscores_application::operations::logs::prune_log::PruneLog;
use croquetscores_application::operations::tournaments::anonymise_players::{
    AnonymisePlayers, ChosenPlayer,
};
use croquetscores_application::operations::tournaments::anonymisings_done::AnonymisingsDone;
use croquetscores_application::operations::tournaments::delete_tournament::DeleteTournament;
use croquetscores_application::operations::tournaments::players_to_anonymise::{
    PlayerToAnonymise, PlayersToAnonymise,
};
use croquetscores_application::operations::tournaments::remove_notable_status::RemoveNotableStatus;
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::TournamentsInUnlistedCountries;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::anonymised_player::PairSide;
use croquetscores_domain::tournaments::value_objects::pair_name::pair_members;
use serde_json::{Value, json};

use super::{asked_once, done, listed_as, not_to_keep, said_by, signed_in_or_refused};
use crate::api::v1::conditional::{object, text};
use crate::errors::{Failed, not_there};
use crate::reader::is_administrator;
use crate::request_body::{number_of, optional_text_of, text_of};
use crate::requested_at::RequestedAt;

const A_MINUTE: u64 = 60 * 1000;

/// The router given, with what an administrator reads and sets on it, the switch for database
/// access being `access`.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_administrator(
    router: Router<Arc<Mediator>>,
    access: &Arc<dyn DatabaseAccess>,
) -> Router<Arc<Mediator>> {
    let (told, turned_off, moved, turned_on) = (
        Arc::clone(access),
        Arc::clone(access),
        Arc::clone(access),
        Arc::clone(access),
    );
    router
        .route(
            "/api/site/api-keys",
            get(api_keys).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/logs",
            get(log_entries).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/logs/prune",
            post(prune_log).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/roles/{role}/accounts",
            get(accounts_with_role)
                .post(add_role)
                .fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/roles/{role}/accounts/{account}/remove",
            post(remove_role).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/countries",
            get(tournaments_in_unlisted_countries).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/remove-notable-status",
            post(remove_notable_status).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/delete",
            post(delete_tournament).fallback(|| async { not_there() }),
        )
        .route("/api/site/players-to-anonymise", get(players_to_anonymise))
        .route("/api/site/players/anonymise", post(anonymise_players))
        .route("/api/site/anonymisings", get(anonymisings_done))
        .route(
            "/api/site/database-access",
            get(move |requested_at: RequestedAt, request: Request| {
                database_access(Arc::clone(&told), requested_at, request)
            })
            .fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/database-access/off",
            post(move |requested_at: RequestedAt, request: Request| {
                turn_off(Arc::clone(&turned_off), requested_at, request)
            })
            .fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/database-access/change",
            post(move |requested_at: RequestedAt, request: Request| {
                move_return(Arc::clone(&moved), requested_at, request)
            })
            .fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/database-access/on",
            post(move |requested_at: RequestedAt, request: Request| {
                turn_on(Arc::clone(&turned_on), requested_at, request)
            })
            .fallback(|| async { not_there() }),
        )
}

// The accounts holding a role, as an administrator lists them, the role named as one is kept:
// "administrator", "ac-world-ranking-officer" or "gc-world-ranking-officer". Somebody who is not
// an administrator is refused by the application, as any refusal is, rather than told the address
// is not there as the administrator's pages are: the addresses are written in the admin's script,
// which every reader signed in is sent, so not being there would hide nothing.
async fn accounts_with_role(
    State(mediator): State<Arc<Mediator>>,
    Path(role): Path<String>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let accounts = mediator
        .query(AccountsWithRole {
            account: reader.value().to_owned(),
            role,
        })
        .await?;
    let listed: Vec<String> = accounts
        .iter()
        .map(|account| object(&[("id", text(&account.id)), ("name", text(&account.name))]))
        .collect();
    Ok(listed_as(&object(&[(
        "accounts",
        format!("[{}]", listed.join(",")),
    )])))
}

// Somebody given a role, by their email address.
async fn add_role(
    State(mediator): State<Arc<Mediator>>,
    Path(role): Path<String>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(said) => said,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(AddRole::new(
            reader,
            role,
            text_of(&said, "emailAddress"),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// A role taken from somebody, by the part of their account's id after "account/", since the whole
// of it has a slash in it and an address has no place for one.
async fn remove_role(
    State(mediator): State<Arc<Mediator>>,
    Path((role, account)): Path<(String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match said_by(request).await? {
        Ok((_, reader)) => reader,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(RemoveRole::new(
            reader,
            role,
            format!("account/{account}"),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// The keys that work, of every account, as an administrator lists them to change the limits of
// one (api_keys.feature), in the order the application answers them.
async fn api_keys(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let keys = mediator
        .query(ApiKeysOfEveryAccount {
            account: reader.value().to_owned(),
        })
        .await?;
    let listed: Vec<String> = keys
        .iter()
        .map(|key| {
            object(&[
                ("id", text(&key.id)),
                ("owner", text(&key.owner)),
                ("label", text(&key.label)),
                ("mayRead", key.may_read.to_string()),
                ("mayWrite", key.may_write.to_string()),
                ("perMinute", number(key.per_minute)),
                ("perDay", number(key.per_day)),
                ("madeAt", text(&key.made_at)),
            ])
        })
        .collect();
    Ok(listed_as(&object(&[(
        "keys",
        format!("[{}]", listed.join(",")),
    )])))
}

// The server's log, the newest first, narrowed to a severity and the more severe, and to the
// entries that mention some text.
async fn log_entries(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let query = request.uri().query();
    let entries = mediator
        .query(LogEntries {
            account: reader.value().to_owned(),
            severity: asked_once(query, "severity"),
            mentioning: asked_once(query, "text"),
        })
        .await?;
    let listed: Vec<String> = entries
        .iter()
        .map(|entry| {
            object(&[
                ("id", text(&entry.id)),
                ("writtenAt", text(&entry.written_at.to_iso_string())),
                ("severity", text(entry.severity.name())),
                ("message", text(&entry.message)),
                ("details", entry.details.to_string()),
            ])
        })
        .collect();
    Ok(listed_as(&object(&[(
        "entries",
        format!("[{}]", listed.join(",")),
    )])))
}

// The log from before the last hour removed, and how many entries that was.
async fn prune_log(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match said_by(request).await? {
        Ok((_, reader)) => reader,
        Err(refused) => return Ok(refused),
    };
    let removed = mediator
        .send(PruneLog::new(reader, requested_at.moment()))
        .await?;
    Ok(not_to_keep(StatusCode::OK, &json!({ "removed": removed })))
}

// The tournaments played in a country the world rankings' list of their sport does not name.
async fn tournaments_in_unlisted_countries(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let tournaments = mediator
        .query(TournamentsInUnlistedCountries {
            account: reader.value().to_owned(),
        })
        .await?;
    let listed: Vec<String> = tournaments
        .iter()
        .map(|tournament| {
            object(&[
                ("name", text(&tournament.name)),
                ("country", text(&tournament.country)),
                ("countryName", text(&tournament.country_name)),
                ("address", text(&tournament.address)),
            ])
        })
        .collect();
    Ok(listed_as(&object(&[(
        "tournaments",
        format!("[{}]", listed.join(",")),
    )])))
}

// A tournament's notable status taken away, by an administrator who judges it neither national nor
// international (administrator_actions.feature). Offered to apps for a while, and not now.
async fn remove_notable_status(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match said_by(request).await? {
        Ok((_, reader)) => reader,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(RemoveNotableStatus::new(
            reader,
            format!("tournament/{id}"),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// A test tournament deleted, as an administrator judges it: its managers told what was written, and
// the tournament archived where `"archive"` is true and nothing else. Only the administrator's
// words are taken from the body, and the tournament is the address's.
async fn delete_tournament(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(said) => said,
        Err(refused) => return Ok(refused),
    };
    mediator
        .send(DeleteTournament::new(
            reader,
            format!("tournament/{id}"),
            text_of(&said, "message"),
            said.get("archive") == Some(&Value::Bool(true)),
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
}

// The players of every tournament the text typed as `search` finds, each with what tells them
// apart and the ids that name them to be anonymised, and the commentaries and notes that say the
// text written out whole, each with what tells it apart and its id (`players_to_anonymise.feature`).
async fn players_to_anonymise(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let found = mediator
        .query(PlayersToAnonymise {
            account: reader.value().to_owned(),
            text: asked_once(request.uri().query(), "search").unwrap_or_default(),
        })
        .await?;
    let players: Vec<Value> = found
        .players
        .iter()
        .map(|player| {
            json!({
                "tournamentId": player.tournament_id,
                "teamId": player.team_id,
                "playerId": player.player_id,
                "name": player.name,
                "worldRankingName": player.world_ranking_name,
                "tournament": player.tournament,
                "website": player.website,
                "starts": player.starts,
                "team": player.team,
                "archived": player.archived,
                "side": player.side.map(PairSide::as_str),
                // What the page says comes off: the name of the side found, or, for a pair
                // found by neither, the whole pair's, which only a pair has to say.
                "pair": player.team_id.is_none() && pair_members(&player.name).is_some(),
                "comesOff": comes_off(player),
            })
        })
        .collect();
    let writing: Vec<Value> = found
        .writing
        .iter()
        .map(|written| {
            json!({
                "kind": written.kind.as_str(),
                "id": written.id,
                "tournamentId": written.tournament_id,
                "title": written.title,
                "tournament": written.tournament,
                "website": written.website,
                "starts": written.starts,
            })
        })
        .collect();
    Ok(listed_as(
        &json!({
            "players": players,
            "more": found.more,
            "writing": writing,
            "moreWriting": found.more_writing,
        })
        .to_string(),
    ))
}

// The name of the side of the pair `player` the search found, which is what anonymising them takes
// off, and nothing where they are no pair or were found by neither side.
fn comes_off(player: &PlayerToAnonymise) -> Option<String> {
    let (first, second) = pair_members(&player.name)?;
    match player.side? {
        PairSide::First => Some(first),
        PairSide::Second => Some(second),
    }
}

// Every anonymising done before, newest first, as an administrator reads them back
// (`anonymisings_done.feature`). The comment names the person who asked, so, like every answer
// here, it is answered for nobody to keep.
async fn anonymisings_done(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let done = mediator
        .query(AnonymisingsDone {
            account: reader.value().to_owned(),
        })
        .await?;
    let listed: Vec<Value> = done
        .iter()
        .map(|anonymising| {
            json!({
                "id": anonymising.id,
                "doneAt": anonymising.done_at.to_iso_string(),
                "doneBy": anonymising.done_by,
                "players": anonymising.players,
                "writing": anonymising.writing,
                "comment": anonymising.comment,
            })
        })
        .collect();
    Ok(listed_as(&json!({ "anonymisings": listed }).to_string()))
}

// The players chosen anonymised, each named as the search answered them: `players` is a list of
// `tournament`, `team` where they played for one, `player`, and `side` where only one side of a
// pair is the person, and `comment` is what the
// administrator wrote of it. `writing` is a list of the commentaries and notes chosen, each its
// `kind`, `commentary` or `note`, and its `id`, and `name` is what is to be taken out of them.
// Whatever is not a list chooses nobody, and a comment or a name left out is an empty one, which
// the application refuses (`anonymise_players.feature`); a kind that is neither is no writing
// chosen.
async fn anonymise_players(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(said) => said,
        Err(refused) => return Ok(refused),
    };
    let players = said
        .get("players")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |chosen| {
            chosen
                .iter()
                .map(|one| ChosenPlayer {
                    tournament: text_of(one, "tournament"),
                    team: optional_text_of(one, "team"),
                    player: text_of(one, "player"),
                    side: optional_text_of(one, "side"),
                })
                .collect()
        });
    let comment = text_of(&said, "comment");
    let writing = said.get("writing").and_then(Value::as_array);
    let chosen_of = |kind: &str| -> Vec<String> {
        writing.map_or_else(Vec::new, |chosen| {
            chosen
                .iter()
                .filter(|one| one.get("kind").and_then(Value::as_str) == Some(kind))
                .map(|one| text_of(one, "id"))
                .collect()
        })
    };
    mediator
        .send(
            AnonymisePlayers::new(reader, players, comment, requested_at.moment()).with_writing(
                chosen_of("commentary"),
                chosen_of("note"),
                text_of(&said, "name"),
            ),
        )
        .await?;
    Ok(done())
}

// Whether the site may use its database, as an administrator sees it from the page for it
// (database_status.feature).
async fn database_access(
    access: Arc<dyn DatabaseAccess>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    if let Err(refused) = administrator_or_refused(&request) {
        return Ok(refused);
    }
    Ok(status_of(access.as_ref(), requested_at.moment()).await)
}

// Access turned off for the minutes sent, with the words sent for readers, an empty text or none
// being no words, and answered with the status after.
async fn turn_off(
    access: Arc<dyn DatabaseAccess>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let said = match said_by_an_administrator(request).await? {
        Ok(said) => said,
        Err(refused) => return Ok(refused),
    };
    let at = requested_at.moment();
    access
        .turn_off(
            number_of(&said, "minutes"),
            at,
            Some(&text_of(&said, "words")),
        )
        .await
        .map_err(refused_as_the_application_refuses)?;
    Ok(status_of(access.as_ref(), at).await)
}

// The expected return moved to the minutes sent. The words are kept as they were where none are
// sent, and replaced where some are, which is none at all where they are empty.
async fn move_return(
    access: Arc<dyn DatabaseAccess>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let said = match said_by_an_administrator(request).await? {
        Ok(said) => said,
        Err(refused) => return Ok(refused),
    };
    let at = requested_at.moment();
    access
        .move_return(
            number_of(&said, "minutes"),
            at,
            optional_text_of(&said, "words").as_deref(),
        )
        .await
        .map_err(refused_as_the_application_refuses)?;
    Ok(status_of(access.as_ref(), at).await)
}

// Access turned on, which it is already where it was not off, and answered with the status after.
async fn turn_on(
    access: Arc<dyn DatabaseAccess>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    if let Err(refused) = said_by_an_administrator(request).await? {
        return Ok(refused);
    }
    access.turn_on().await?;
    Ok(status_of(access.as_ref(), requested_at.moment()).await)
}

// The body, read before the reader is asked, where the reader is an administrator, or the
// answer that refuses them.
async fn said_by_an_administrator(request: Request) -> Result<Result<Value, Response>, Failed> {
    let refused = administrator_or_refused(&request);
    let said = said_by(request).await?;
    Ok(match (said, refused) {
        (Err(refused), _) | (_, Err(refused)) => Err(refused),
        (Ok((said, _)), Ok(())) => Ok(said),
    })
}

// A refusal of the switch's, made the refusal the application makes, so that it is answered with
// its code, and not as a failure. Anything else is a failure.
fn refused_as_the_application_refuses(failure: Failure) -> Failed {
    match failure.downcast_ref::<DatabaseAccessRefused>() {
        Some(refused) => Failed(Box::new(Refused::new(
            refused.code().as_str(),
            refused.message(),
        ))),
        None => Failed(failure),
    }
}

// Nobody signed in is told so, and anybody signed in who is no administrator is refused as the
// application refuses them, since the switch is touched here and not by the application.
fn administrator_or_refused(request: &Request) -> Result<(), Response> {
    signed_in_or_refused(request.extensions())?;
    if is_administrator(request.extensions()) {
        Ok(())
    } else {
        Err(not_to_keep(
            StatusCode::UNPROCESSABLE_ENTITY,
            &json!({ "error": "Account.NotAnAdministrator" }),
        ))
    }
}

// Access as it is at `now`: on, or off with when it was turned off, when it is expected back, the
// minutes until then, rounded up as the page readers are shown rounds them and none once the
// estimate has passed, and the words readers are told, where there are any.
async fn status_of(access: &dyn DatabaseAccess, now: ReadOnlyDate) -> Response {
    let DatabaseAccessState::Off {
        turned_off_at,
        expected_back_at,
        words,
    } = access.current().await
    else {
        return listed_as(&object(&[("off", false.to_string())]));
    };
    let mut fields = vec![
        ("off", true.to_string()),
        ("turnedOffAt", text(&turned_off_at.to_iso_string())),
        ("expectedBackAt", text(&expected_back_at.to_iso_string())),
    ];
    let left = u64::try_from(expected_back_at.to_millis() - now.to_millis()).unwrap_or(0);
    if left > 0 {
        fields.push(("minutes", left.div_ceil(A_MINUTE).to_string()));
    }
    if let Some(words) = words {
        fields.push(("words", text(&words)));
    }
    listed_as(&object(&fields))
}

// A number as JavaScript writes one: a whole number without a fraction, and one that is no
// number as null.
fn number(value: f64) -> String {
    const WHOLE_AT_MOST: f64 = 9_007_199_254_740_991.0;
    if value.fract() == 0.0 && value.abs() <= WHOLE_AT_MOST {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a whole number no larger than a double holds exactly"
        )]
        let whole = value as i64;
        whole.to_string()
    } else {
        serde_json::Value::from(value).to_string()
    }
}
