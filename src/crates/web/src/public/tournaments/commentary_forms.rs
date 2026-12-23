//! The two forms of a tournament's commentaries, drawn alike: the page that starts a commentary, at
//! the tournament's commentaries page followed by "create" (`start_commentary.feature`), and the
//! page that changes a commentary's title, at its address followed by "edit", reached from the
//! pencil beside its title (`change_commentary_title.feature`).
//!
//! Starting one asks for a title and nothing else: what the commentary says is written on its own
//! page, which the reader is taken to once it is started. It is where a reader begins to write, so
//! they are asked to agree to the terms of use for those who write, by ticking a box, and a
//! commentary is not started without it. Any account will do. Changing the title holds the title
//! the commentary has now, so that a small correction is a small edit, and only the commentary's
//! writer has the page; anybody else is answered as though it were not there. On both, a title
//! that breaks a rule, or that another commentary on the tournament has, is said beneath the field
//! with what was typed put back, and the field puts no limit on what is typed, since a title is
//! counted as a reader counts it, which a browser does not. A reader not signed in is sent to sign
//! in and brought back. Neither needs scripting.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::broken_rule::BrokenRule;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::broken_by;
use croquetscores_application::operations::tournaments::its_commentaries::change_commentary_title::ChangeCommentaryTitle;
use croquetscores_application::operations::tournaments::public_pages::public_commentaries_of_tournament::PublicCommentariesOfTournament;
use croquetscores_application::operations::tournaments::its_commentaries::start_commentary::StartCommentary;
use croquetscores_application::operations::tournaments::public_pages::tournament_of_page::TournamentHeading;
use croquetscores_domain::refused::Refused;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::dialog::{Dialog, Field, Kind, render_dialog};
use crate::page::form::{Typed, refused_form, typed_in};
use crate::page::layout::{Frame, Shell, Tournament, render};
use crate::page::theme::theme_of;
use crate::public::PublicPages;
use crate::public::accounts::profile::{account_forgotten, to_sign_in};
use crate::public::site_pages::terms_of_use::{agreed, agreeing_to, not_agreed};
use crate::public::tournaments::commentary::{
    COMMENTARY_PATH, CommentaryAsked, commentary_of, gone_since_asked,
};
use crate::public::tournaments::tournament_pages::{is_a_year, refused_as};
use crate::readers::reader::{has_password, reader_known, reader_of};
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::encode_uri;

// What the commentary refuses of a title that is the title's to put right, said beneath the field
// as a rule the title breaks is.
const TITLE_TAKEN: &str = "Commentary.TitleTaken";

// The field a title is typed in, holding what was typed.
fn title_field(speaking: &Speaking<'_>, typed: &Typed) -> Field {
    Field {
        name: "title".to_owned(),
        label: speaking.say("startCommentary.titleField", &HashMap::new()),
        kind: Kind::Text {
            value: typed.get("title").cloned(),
            suggestions: None,
        },
        autocomplete: "off".to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when: None,
    }
}

fn dialog_of(title: String, action: String, fields: Vec<Field>, submit: String) -> Dialog {
    Dialog {
        title,
        action,
        fields,
        submit,
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

// `dialog` drawn for a reader signed in, in the bare frame, under the tournament's name, answered
// with `status`. Asked of somebody signed in, and holding what they typed when refused.
fn show(
    pages: &PublicPages,
    request: &Parts,
    tournament: &TournamentHeading,
    dialog: &Dialog,
    status: StatusCode,
) -> Response {
    let extensions = &request.extensions;
    let body = render_dialog(dialog);
    let path = request
        .uri
        .path_and_query()
        .map_or(request.uri.path(), |written| written.as_str());
    let drawn = render(
        &pages.assets,
        &Shell {
            title: &dialog.title,
            description: None,
            header_title: None,
            tournament: Some(Tournament {
                name: &tournament.name,
                address: &tournament.address,
                subtitle: tournament.subtitle.as_deref(),
            }),
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: None,
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: true,
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path,
            frame: Frame::Bare,
            body: &body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    let kept = if status == StatusCode::OK {
        "private, no-cache"
    } else {
        "no-store"
    };
    (
        status,
        [
            (CACHE_CONTROL, kept),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

fn to(address: &str) -> Response {
    (
        StatusCode::SEE_OTHER,
        [(LOCATION, encode_uri(&format!("/{address}")))],
    )
        .into_response()
}

// What `failure` says is wrong with what was typed: the rules it broke, or the title another
// commentary has, said beneath the field. Nothing where it is not about what was typed.
fn broken_in(failure: &Failure) -> Option<Vec<BrokenRule>> {
    if let Some(broken) = broken_by(failure) {
        return Some(broken.to_vec());
    }
    (failure.downcast_ref::<Refused>().map(Refused::code) == Some(TITLE_TAKEN)).then(|| {
        vec![BrokenRule {
            code: TITLE_TAKEN,
            fields: vec![Cow::Borrowed("title")],
        }]
    })
}

/// The router given, with both pages on it: shown, and sent.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_commentary_forms(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let (start_shown, start_sent) = (Arc::clone(pages), Arc::clone(pages));
    let (change_shown, change_sent) = (Arc::clone(pages), Arc::clone(pages));
    router
        .route(
            "/{year}/{sport}/{slug}/commentaries/create",
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      asked: Result<Path<(String, String, String)>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    start_opened(&start_shown, &mediator, &asked, &parts).await
                },
            )
            .post(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      asked: Result<Path<(String, String, String)>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    start(&start_sent, &mediator, &asked, request, requested_at).await
                },
            ),
        )
        .route(
            &format!("{COMMENTARY_PATH}/edit"),
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      asked: Result<Path<CommentaryAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    change_opened(&change_shown, &mediator, &asked, &parts).await
                },
            )
            .post(
                move |State(mediator): State<Arc<Mediator>>,
                      requested_at: RequestedAt,
                      asked: Result<Path<CommentaryAsked>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path(asked)) = asked else {
                        return Ok(not_there());
                    };
                    change(&change_sent, &mediator, &asked, request, requested_at).await
                },
            ),
        )
}

// The form that starts a commentary on the tournament at `address`.
fn start_form(speaking: &Speaking<'_>, address: &str, typed: &Typed) -> Dialog {
    let nothing = HashMap::new();
    dialog_of(
        speaking.say("startCommentary.title", &nothing),
        format!("/{address}/commentaries/create"),
        vec![title_field(speaking, typed), agreeing_to(speaking, typed)],
        speaking.say("startCommentary.submit", &nothing),
    )
}

// The tournament the address names, as a reader may follow it, with its commentaries, or nothing
// where there is none, which answers the page as one that is not there.
async fn tournament_of(
    mediator: &Mediator,
    request: &Parts,
    (year, sport, slug): &(String, String, String),
) -> Result<
    Option<croquetscores_application::operations::tournaments::public_pages::public_commentaries_of_tournament::TournamentCommentariesToRead>,
    Failed,
>{
    if !is_a_year(year) {
        return Ok(None);
    }
    match mediator
        .query(PublicCommentariesOfTournament {
            website: website_of(&request.extensions).host().to_owned(),
            address: format!("{year}/{sport}/{slug}"),
        })
        .await
    {
        Ok(asked) => Ok(Some(asked)),
        Err(failure)
            if refused_as(
                &failure,
                &["PublicCommentariesOfTournament.NoSuchTournament"],
            ) =>
        {
            Ok(None)
        }
        Err(failure) => Err(Failed(failure)),
    }
}

async fn start_opened(
    pages: &PublicPages,
    mediator: &Mediator,
    asked: &(String, String, String),
    request: &Parts,
) -> Result<Response, Failed> {
    if reader_of(&request.extensions).is_none() {
        return Ok(to_sign_in(request));
    }
    let Some(found) = tournament_of(mediator, request, asked).await? else {
        return Ok(not_there());
    };
    let speaking = speaking_of(&request.extensions);
    let form = start_form(&speaking, &found.tournament.address, &Typed::new());
    Ok(show(
        pages,
        request,
        &found.tournament,
        &form,
        StatusCode::OK,
    ))
}

async fn start(
    pages: &PublicPages,
    mediator: &Mediator,
    asked: &(String, String, String),
    request: Request,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let Some(reader) = reader_of(&parts.extensions) else {
        return Ok(to_sign_in(&parts));
    };
    let Some(found) = tournament_of(mediator, &parts, asked).await? else {
        return Ok(not_there());
    };
    let speaking = speaking_of(&parts.extensions);
    let typed = typed_in(&said_in(&parts.headers, body).await?);
    let refused = |broken: &[BrokenRule]| {
        let form = start_form(&speaking, &found.tournament.address, &typed);
        show(
            pages,
            &parts,
            &found.tournament,
            &refused_form(&form, &typed, broken, &speaking),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
    };
    // Not started without the box ticked, and before the commentary is asked for at all.
    if !agreed(&typed) {
        return Ok(refused(&[not_agreed()]));
    }
    let started = mediator
        .send(StartCommentary::new(
            reader.value(),
            found.id.as_str(),
            typed.get("title").cloned().unwrap_or_default(),
            requested_at.moment(),
        ))
        .await;
    let id = match started {
        Ok(id) => id,
        Err(failure) => {
            // Forgetting an account ends its sessions afterwards, not with it, so a form sent in
            // between comes from a reader signed in to nothing.
            if account_forgotten(&failure) {
                return Ok(to_sign_in(&parts));
            }
            if let Some(broken) = broken_in(&failure) {
                return Ok(refused(&broken));
            }
            if gone_since_asked(&failure) {
                return Ok(not_there());
            }
            return Err(Failed(failure));
        }
    };
    // Found again by its id, since the slug it was given is the tournament's to choose.
    let after = tournament_of(mediator, &parts, asked).await?;
    let address = after
        .as_ref()
        .and_then(|after| {
            after
                .commentaries
                .iter()
                .find(|each| each.id == id.value())
                .map(|each| each.address.clone())
        })
        .unwrap_or_else(|| format!("{}/commentaries", found.tournament.address));
    Ok(to(&address))
}

// The form that changes the title of the commentary at `address`.
fn change_form(speaking: &Speaking<'_>, address: &str, typed: &Typed) -> Dialog {
    let nothing = HashMap::new();
    dialog_of(
        speaking.say("changeCommentaryTitle.title", &nothing),
        format!("/{address}/edit"),
        vec![title_field(speaking, typed)],
        speaking.say("changeCommentaryTitle.submit", &nothing),
    )
}

async fn change_opened(
    pages: &PublicPages,
    mediator: &Mediator,
    asked: &CommentaryAsked,
    request: &Parts,
) -> Result<Response, Failed> {
    if reader_of(&request.extensions).is_none() {
        return Ok(to_sign_in(request));
    }
    let Some(found) = commentary_of(mediator, request, asked)
        .await?
        .filter(|found| found.commentary.written_by_reader)
    else {
        return Ok(not_there());
    };
    let speaking = speaking_of(&request.extensions);
    let typed = Typed::from([("title".to_owned(), found.commentary.title.clone())]);
    let form = change_form(&speaking, &found.commentary.address, &typed);
    Ok(show(
        pages,
        request,
        &found.tournament,
        &form,
        StatusCode::OK,
    ))
}

async fn change(
    pages: &PublicPages,
    mediator: &Mediator,
    asked: &CommentaryAsked,
    request: Request,
    requested_at: RequestedAt,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let Some(reader) = reader_of(&parts.extensions) else {
        return Ok(to_sign_in(&parts));
    };
    let Some(found) = commentary_of(mediator, &parts, asked)
        .await?
        .filter(|found| found.commentary.written_by_reader)
    else {
        return Ok(not_there());
    };
    let speaking = speaking_of(&parts.extensions);
    let typed = typed_in(&said_in(&parts.headers, body).await?);
    let Err(failure) = mediator
        .send(ChangeCommentaryTitle::new(
            reader.value(),
            found.id.as_str(),
            found.commentary.id.as_str(),
            typed.get("title").cloned().unwrap_or_default(),
            requested_at.moment(),
        ))
        .await
    else {
        // The commentary keeps its slug, and so is where it was.
        return Ok(to(&found.commentary.address));
    };
    if account_forgotten(&failure) {
        return Ok(to_sign_in(&parts));
    }
    if let Some(broken) = broken_in(&failure) {
        let form = change_form(&speaking, &found.commentary.address, &typed);
        return Ok(show(
            pages,
            &parts,
            &found.tournament,
            &refused_form(&form, &typed, &broken, &speaking),
            StatusCode::UNPROCESSABLE_ENTITY,
        ));
    }
    if gone_since_asked(&failure) {
        return Ok(not_there());
    }
    Err(Failed(failure))
}
