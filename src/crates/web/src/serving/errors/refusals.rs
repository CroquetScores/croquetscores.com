//! What a failed request is answered with, in `serving/errors.rs`: nothing there, the database
//! busy, the rules broken, and the site unavailable.

use axum::http::header::RETRY_AFTER;
use axum::http::response::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::Response;
use croquetscores_application::mediator::broken_rule::BrokenRule;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::database::database_busy::DATABASE_BUSY;
use croquetscores_application::ports::logs::server_log::Severity;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

use super::answers::{json_answer, page_answer, said_to};
use super::logging::{RequestLog, details};
use super::mapping::{Asked, Mapping, RETRY_AFTER_SECONDS, Said, UNAVAILABLE, standing_of};

impl Mapping {
    pub(super) fn nothing_there(&self, asked: &Asked, parts: Parts) -> Response {
        if asked.wants_json() {
            let said = Said {
                code: "Route.NotFound",
                message: "There is nothing at that address.",
                field: None,
            };
            let body = said_to(asked, &said, json!({ "error": "NotFound" }), Map::new());
            return json_answer(parts, StatusCode::NOT_FOUND, &body);
        }
        let page = self.page(&parts.extensions, asked, "errors.notFound", None, "");
        page_answer(parts, StatusCode::NOT_FOUND, page)
    }

    // Every connection in use, warned of with how the pool stood, where the refusal says.
    pub(super) fn busy(
        &self,
        asked: &Asked,
        failure: &Failure,
        parts: Parts,
        log: &RequestLog,
    ) -> Response {
        let mut said = details([("code", Value::from(DATABASE_BUSY))]);
        if let Some(standing) = standing_of(failure) {
            for (name, count) in [
                ("connections", standing.connections),
                ("free", standing.free),
                ("waiting", standing.waiting),
            ] {
                said.insert(name.to_owned(), Value::from(count));
            }
        }
        log.write(
            Severity::Warn,
            "Every connection to the database was in use.",
            said,
        );
        self.unavailable(asked, DATABASE_BUSY, parts)
    }

    // Every rule the request broke, by code, logged as information and answered to the caller.
    pub(super) fn broke_rules(
        &self,
        asked: &Asked,
        rules: &[BrokenRule],
        parts: Parts,
        log: &RequestLog,
    ) -> Response {
        let broken: Vec<Value> = rules
            .iter()
            .map(|rule| json!({ "code": rule.code, "fields": rule.fields }))
            .collect();
        log.write(
            Severity::Info,
            "Request refused",
            details([("broken", Value::from(broken.clone()))]),
        );
        if asked.wants_json() {
            let first = rules.first();
            let said = Said {
                code: first.map_or("Request.Invalid", |rule| rule.code),
                message: "The request broke a rule.",
                field: first
                    .and_then(|rule| rule.fields.first())
                    .map(|field| &**field),
            };
            let body = said_to(
                asked,
                &said,
                json!({ "error": "Request.Invalid", "broken": broken }),
                details([("broken", Value::from(broken.clone()))]),
            );
            return json_answer(parts, StatusCode::UNPROCESSABLE_ENTITY, &body);
        }
        let page = self.page(
            &parts.extensions,
            asked,
            "errors.refused",
            Some(("errors.refusedDetail", &HashMap::new())),
            "",
        );
        page_answer(parts, StatusCode::UNPROCESSABLE_ENTITY, page)
    }

    // The site unable to answer just now, for `code`: the same for a page and for the API, with
    // how long to wait before asking again.
    pub(super) fn unavailable(&self, asked: &Asked, code: &str, parts: Parts) -> Response {
        let mut response = if asked.wants_json() {
            let said = Said {
                code,
                message: UNAVAILABLE,
                field: None,
            };
            let body = said_to(asked, &said, json!({ "error": code }), Map::new());
            json_answer(parts, StatusCode::SERVICE_UNAVAILABLE, &body)
        } else {
            let page = self.page(
                &parts.extensions,
                asked,
                "errors.unavailable",
                Some(("errors.unavailableDetail", &HashMap::new())),
                "",
            );
            page_answer(parts, StatusCode::SERVICE_UNAVAILABLE, page)
        };
        response
            .headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from_static(RETRY_AFTER_SECONDS));
        response
    }
}
