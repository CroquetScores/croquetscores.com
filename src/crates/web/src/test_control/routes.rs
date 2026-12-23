//! The site's test control, in `test_control.rs`: the routes it answers, each with whatever it was
//! given to answer them.

use super::accounts::{
    account_of_a_session, ask_for_a_way_back_in, ask_to_forget, change_a_role, check_a_password,
    count_accounts, count_sessions, emails_queued, forget_an_account, link_a_google_account,
    make_an_account, name_an_account, start_a_session, whether_sessions_hold, write_emails,
};
use super::clock::{now, put_the_clock_back, set_the_clock};
use super::competitions::what_a_competition_holds;
use super::database_access::{database_access_told, switch_database_access};
use super::forgetting::forget;
use super::limits::{count_failed_sign_ins, write_askings, write_failed_sign_ins};
use super::notes::{
    add_a_comment, delete_a_comment, edit_a_comment, start_a_commentary,
    what_notes_a_tournament_holds,
};
use super::tournaments::{
    Part, add_a_team, add_a_team_player, archive_a_team, change_a_team, give_a_part,
    make_a_tournament, tournament_contents, update_a_tournament, what_a_tournament_holds,
};
use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::middleware::Next;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::{get, post};
use croquetscores_application::mediator::Mediator;
use std::sync::Arc;

use super::{
    PREFIX, TestControl, reader_check, rearranging, world_ranking_countries, world_ranking_players,
};

// A call the control has nothing for, handed on to the rest of the site. The rest of the site is
// what the layer put on the call as it reached the control, since the routes are made once and a
// call's way on is its own, and it is taken off again so that the call goes on as it came. The
// router puts nothing else on a call: what it can put there, the route it matched, is left out of
// the features axum is built with (Cargo.toml).
pub(super) async fn hand_on(mut request: Request) -> Response {
    match request.extensions_mut().remove::<Next>() {
        Some(next) => next.run(request).await,
        // Not reached: the routes are asked only by the layer, which puts the way on there first.
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

impl TestControl {
    // What the control answers, beneath its prefix. Asked only by a call that carried the token.
    // Each route is written out whole rather than nested under the prefix, since what is handed on
    // is set on the routes as they are, and a router nested inside another keeps its own.
    pub(super) fn routes(&self, mediator: &Arc<Mediator>) -> Router {
        let routes = [
            self.kept_routes(),
            self.database_access_routes(),
            self.account_routes(mediator),
            self.session_routes(mediator),
            self.tournament_routes(mediator),
            self.tournament_making_routes(mediator),
            self.commentary_routes(mediator),
        ]
        .into_iter()
        .flatten()
        .fold(self.clock_and_counting_routes(), Router::merge);
        // Only where the site has been given the stand-in, so that a site that was not has no
        // address for it, as `account_routes` says.
        let routes = match &self.stand_in {
            Some(stand_in) => routes.merge(reader_check::routes(stand_in)),
            None => routes,
        };
        let routes = match &self.listed_countries {
            Some(listed) => routes.merge(world_ranking_countries::routes(listed)),
            None => routes,
        };
        let routes = routes.merge(world_ranking_players::routes(
            &self.pool,
            &self.clock.clock(),
        ));
        routes
            .method_not_allowed_fallback(hand_on)
            .fallback(hand_on)
    }

    // The control's own: the clock, forgetting, the build, and what signing in and asking for a way
    // back in count.
    fn clock_and_counting_routes(&self) -> Router {
        let (told, set, reset) = (self.clock.clone(), self.clock.clone(), self.clock.clone());
        let put_back = self.clock.clone();
        let (failed_at, asked_at) = (self.clock.clone(), self.clock.clone());
        let (pool, written, counted) = (self.pool.clone(), self.pool.clone(), self.pool.clone());
        let asked = self.pool.clone();
        let (reads, stand_in) = (self.reads.clone(), self.stand_in.clone());
        let listed = self.listed_countries.clone();
        let (named, deployed, built) = (
            Arc::clone(&self.build),
            Arc::clone(&self.build),
            Arc::clone(&self.build),
        );
        Router::new()
            .route(
                &format!("{PREFIX}/clock"),
                get(move || {
                    let now = now(&told.clock());
                    async move { now }
                })
                .post(move |request: Request| set_the_clock(set.clone(), request))
                .delete(move || {
                    let put_back = put_the_clock_back(&put_back);
                    async move { put_back }
                }),
            )
            .route(
                &format!("{PREFIX}/reset"),
                post(move || {
                    forget(
                        pool.clone(),
                        reset.clone(),
                        reads.clone(),
                        stand_in.clone(),
                        listed.clone(),
                        Arc::clone(&built),
                    )
                }),
            )
            // What the site's build is named now, and the site said to have been deployed again,
            // as a deploy would leave it: naming a build the admin open in a browser was not
            // loaded as.
            .route(
                &format!("{PREFIX}/build"),
                get(move || {
                    let named = Arc::clone(&named);
                    async move {
                        (
                            [(CONTENT_TYPE, "application/json; charset=utf-8")],
                            serde_json::json!({ "build": named.named() }).to_string(),
                        )
                    }
                })
                .post(move || {
                    let deployed = Arc::clone(&deployed);
                    async move {
                        deployed.deploy_again();
                        (
                            [(CONTENT_TYPE, "application/json; charset=utf-8")],
                            serde_json::json!({ "build": deployed.named() }).to_string(),
                        )
                    }
                }),
            )
            .route(
                &format!("{PREFIX}/signins/failed"),
                get(move |request: Request| count_failed_sign_ins(counted.clone(), request)).post(
                    move |request: Request| {
                        write_failed_sign_ins(written.clone(), failed_at.clock(), request)
                    },
                ),
            )
            .route(
                &format!("{PREFIX}/askings"),
                post(move |request: Request| {
                    write_askings(asked.clone(), asked_at.clock(), request)
                }),
            )
    }

    // Only where the site has been given what says what a tournament holds.
    fn kept_routes(&self) -> Option<Router> {
        let kept = self.kept.as_ref()?;
        Some({
            let (kept, noted, played) = (Arc::clone(kept), Arc::clone(kept), Arc::clone(kept));
            Router::new()
                .route(
                    &format!("{PREFIX}/tournaments/kept"),
                    get(move |request: Request| {
                        what_a_tournament_holds(Arc::clone(&kept), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/notes/kept"),
                    get(move |request: Request| {
                        what_notes_a_tournament_holds(Arc::clone(&noted), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/competitions/kept"),
                    get(move |request: Request| {
                        what_a_competition_holds(Arc::clone(&played), request)
                    }),
                )
        })
    }

    // Only where the site has been given the switch, as for the accounts.
    fn database_access_routes(&self) -> Option<Router> {
        let access = self.database_access.as_ref()?;
        Some({
            let (told, switched) = (Arc::clone(access), Arc::clone(access));
            let switched_at = self.clock.clone();
            Router::new().route(
                &format!("{PREFIX}/database-access"),
                get(move || database_access_told(Arc::clone(&told))).post(
                    move |request: Request| {
                        switch_database_access(Arc::clone(&switched), switched_at.clock(), request)
                    },
                ),
            )
        })
    }

    // Only where the site has been given what accounts are found with, so that a site that was not
    // has no addresses for them, and a call to one is handed on as any other is.
    fn account_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref()?;
        Some({
            let (making, made_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (counting, naming) = (Arc::clone(accounts), Arc::clone(accounts));
            let (giving, linking) = (Arc::clone(accounts), Arc::clone(accounts));
            let (asking, asked_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (forgetting, forgotten_by) = (Arc::clone(accounts), Arc::clone(mediator));
            Router::new()
                .route(
                    &format!("{PREFIX}/accounts"),
                    post(move |request: Request| {
                        make_an_account(Arc::clone(&made_by), Arc::clone(&making), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/count"),
                    get(move |request: Request| count_accounts(Arc::clone(&counting), request)),
                )
                .route(
                    &format!("{PREFIX}/accounts/name"),
                    get(move |request: Request| name_an_account(Arc::clone(&naming), request)),
                )
                .route(
                    &format!("{PREFIX}/accounts/role"),
                    post(move |request: Request| change_a_role(Arc::clone(&giving), request)),
                )
                .route(
                    &format!("{PREFIX}/accounts/google"),
                    post(move |request: Request| {
                        link_a_google_account(Arc::clone(&linking), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/ask-to-forget"),
                    post(move |request: Request| {
                        ask_to_forget(Arc::clone(&asked_by), Arc::clone(&asking), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/forget"),
                    post(move |request: Request| {
                        forget_an_account(
                            Arc::clone(&forgotten_by),
                            Arc::clone(&forgetting),
                            request,
                        )
                    }),
                )
        })
    }

    // The sessions, the ways back in and the emails of the accounts, where `account_routes` are.
    fn session_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref()?;
        Some({
            let queued = Arc::clone(accounts);
            let (checking, way_back_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (writing, written_at) = (Arc::clone(accounts), self.clock.clone());
            let (starting, started_at) = (Arc::clone(accounts), self.clock.clone());
            let (whose, holding) = (Arc::clone(accounts), Arc::clone(accounts));
            let sessions_counted = Arc::clone(accounts);
            Router::new()
                .route(
                    &format!("{PREFIX}/sessions"),
                    post(move |request: Request| {
                        start_a_session(Arc::clone(&starting), started_at.clock(), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/sessions"),
                    get(move |request: Request| {
                        count_sessions(Arc::clone(&sessions_counted), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/sessions/holds"),
                    get(move |request: Request| {
                        whether_sessions_hold(Arc::clone(&holding), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/sessions/account"),
                    get(move |request: Request| account_of_a_session(Arc::clone(&whose), request)),
                )
                .route(
                    &format!("{PREFIX}/accounts/way-back"),
                    post(move |request: Request| {
                        ask_for_a_way_back_in(Arc::clone(&way_back_by), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/accounts/password"),
                    post(move |request: Request| check_a_password(Arc::clone(&checking), request)),
                )
                .route(
                    &format!("{PREFIX}/emails/written"),
                    post(move |request: Request| {
                        write_emails(Arc::clone(&writing), written_at.clock(), request)
                    }),
                )
                .route(
                    &format!("{PREFIX}/emails"),
                    get(move |request: Request| emails_queued(Arc::clone(&queued), request)),
                )
        })
    }

    // Only where the site has been given both what makes tournaments and what finds the accounts
    // they are made as, so that a site that was not has no addresses for them, as
    // `account_routes` says.
    fn tournament_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref().filter(|_| self.tournaments)?;
        Some({
            let (teaming, teamed_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (retiring, retired_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (teamed_at, retired_at) = (self.clock.clone(), self.clock.clone());
            let (renaming, renamed_by, renamed_at) = (
                Arc::clone(accounts),
                Arc::clone(mediator),
                self.clock.clone(),
            );
            Router::new()
                .merge(tournament_contents(mediator, accounts, &self.clock))
                .merge(rearranging::routes(mediator, accounts, &self.clock.clock()))
                .route(
                    &format!("{PREFIX}/tournaments/teams"),
                    post(move |request: Request| {
                        add_a_team(
                            Arc::clone(&teamed_by),
                            Arc::clone(&teaming),
                            teamed_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/teams/update"),
                    post(move |request: Request| {
                        change_a_team(
                            Arc::clone(&renamed_by),
                            Arc::clone(&renaming),
                            renamed_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/teams/archive"),
                    post(move |request: Request| {
                        archive_a_team(
                            Arc::clone(&retired_by),
                            Arc::clone(&retiring),
                            retired_at.clock(),
                            request,
                        )
                    }),
                )
        })
    }

    // Making and changing tournaments, and giving their parts, where `tournament_routes` are.
    fn tournament_making_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref().filter(|_| self.tournaments)?;
        Some({
            let (creating, created_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (updating, updated_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (created_at, updated_at) = (self.clock.clone(), self.clock.clone());
            let (managing, managed_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (scoring, scored_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (managed_at, scored_at) = (self.clock.clone(), self.clock.clone());
            Router::new()
                .route(
                    &format!("{PREFIX}/tournaments"),
                    post(move |request: Request| {
                        make_a_tournament(
                            Arc::clone(&created_by),
                            Arc::clone(&creating),
                            created_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/update"),
                    post(move |request: Request| {
                        update_a_tournament(
                            Arc::clone(&updated_by),
                            Arc::clone(&updating),
                            updated_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/managers"),
                    post(move |request: Request| {
                        give_a_part(
                            Arc::clone(&managed_by),
                            Arc::clone(&managing),
                            managed_at.clock(),
                            Part::Manager,
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/scorers"),
                    post(move |request: Request| {
                        give_a_part(
                            Arc::clone(&scored_by),
                            Arc::clone(&scoring),
                            scored_at.clock(),
                            Part::Scorer,
                            request,
                        )
                    }),
                )
        })
    }

    // Commentaries, their comments, and the players of teams, where `tournament_routes` are.
    fn commentary_routes(&self, mediator: &Arc<Mediator>) -> Option<Router> {
        let accounts = self.accounts.as_ref().filter(|_| self.tournaments)?;
        Some({
            let (starting, started_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (adding, added_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (editing, edited_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let (deleting, deleted_by) = (Arc::clone(accounts), Arc::clone(mediator));
            let started_at = self.clock.clone();
            let (added_at, edited_at) = (self.clock.clone(), self.clock.clone());
            let deleted_at = self.clock.clone();
            let (joining, joined_by, joined_at) = (
                Arc::clone(accounts),
                Arc::clone(mediator),
                self.clock.clone(),
            );
            Router::new()
                .route(
                    &format!("{PREFIX}/tournaments/commentaries"),
                    post(move |request: Request| {
                        start_a_commentary(
                            Arc::clone(&started_by),
                            Arc::clone(&starting),
                            started_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/commentaries/comments"),
                    post(move |request: Request| {
                        add_a_comment(
                            Arc::clone(&added_by),
                            Arc::clone(&adding),
                            added_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/commentaries/comments/edit"),
                    post(move |request: Request| {
                        edit_a_comment(
                            Arc::clone(&edited_by),
                            Arc::clone(&editing),
                            edited_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/commentaries/comments/delete"),
                    post(move |request: Request| {
                        delete_a_comment(
                            Arc::clone(&deleted_by),
                            Arc::clone(&deleting),
                            deleted_at.clock(),
                            request,
                        )
                    }),
                )
                .route(
                    &format!("{PREFIX}/tournaments/teams/players"),
                    post(move |request: Request| {
                        add_a_team_player(
                            Arc::clone(&joined_by),
                            Arc::clone(&joining),
                            joined_at.clock(),
                            request,
                        )
                    }),
                )
        })
    }
}
