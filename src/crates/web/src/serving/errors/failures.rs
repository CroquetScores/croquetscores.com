//! What a failed request is answered with, in `serving/errors.rs`: the failures that are the site's
//! own.

use crate::languages::page_words::speaking_of;
use crate::serving::errors::logging::FailedRequest;
use crate::serving::site::site_name_of;
use crate::writing::escape::escape;
use axum::http::StatusCode;
use axum::http::response::Parts;
use axum::response::Response;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::broken_by;
use croquetscores_application::ports::database::database_busy::DATABASE_BUSY;
use croquetscores_application::ports::database::database_unreachable::DATABASE_UNREACHABLE;
use croquetscores_application::ports::logs::server_log::Severity;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

use super::answers::{encode_uri_component, json_answer, page_answer, said_to, told};
use super::api_error;
use super::logging::{RequestLog, details, written};
use super::mapping::{Asked, Mapping, Said, UNREADABLE, code_of, the_callers};
use super::with_status::WithStatus;

impl Mapping {
    pub(super) fn failed(
        &self,
        asked: &Asked,
        failure: &Failure,
        parts: Parts,
        log: &RequestLog,
    ) -> Response {
        // Every connection busy is the site being asked for more than it holds connections for,
        // and the database is there. A warning, and no email to the administrator: it is for
        // whoever reads the log to see whether the limit is too low or something is holding them,
        // which is what how the pool stood tells them, where the refusal says it.
        if code_of(failure) == Some(DATABASE_BUSY) {
            return self.busy(asked, failure, parts, log);
        }
        // The database being out of reach is the site being unable to answer, and is said as
        // that: not the caller's mistake, and not the server having been built wrongly, which is
        // what falling through would say. It is answered the same for a page and for the API,
        // with what to do about it, and without where the database is, which is for the log.
        if code_of(failure) == Some(DATABASE_UNREACHABLE) {
            log.write(
                Severity::Error,
                "The database could not be reached.",
                details([
                    ("err", written(failure)),
                    ("code", Value::from(DATABASE_UNREACHABLE)),
                ]),
            );
            self.given
                .database_outage
                .tell(&told(asked, &parts.extensions), Arc::new(log.clone()));
            return self.unavailable(asked, DATABASE_UNREACHABLE, parts);
        }

        // A request that broke its rules is the caller's mistake, not the server's, and is
        // neither answered nor logged as the server failing. The caller is owed every rule it
        // broke, by code, so that it can say so to whoever typed it. A form does not get here: it
        // shows itself again. What gets here is the API, and a page that has no form to show.
        //
        // The mediator's other refusals, a request nobody handles, one through the wrong door,
        // are mistakes in how the application was put together, which the caller could have done
        // nothing about, so they fall through to be the server's own failure below.
        if let Some(rules) = broken_by(failure) {
            return self.broke_rules(asked, rules, parts, log);
        }

        // A tournament's refusal is as much the caller's to hear as a broken rule: a tournament
        // that finishes before it starts, a reader who no longer manages it. The API passes on its
        // code, which is the contract, for the caller to say in its own words. A page has no form
        // here to show again, so it falls through to what it did before.
        if asked.wants_json()
            && let Some((code, message)) = the_callers(failure)
        {
            log.write(
                Severity::Info,
                "Request refused",
                details([("code", Value::from(code.as_str()))]),
            );
            let said = Said {
                code: &code,
                message: &message,
                field: None,
            };
            let body = said_to(asked, &said, json!({ "error": code }), Map::new());
            return json_answer(parts, StatusCode::UNPROCESSABLE_ENTITY, &body);
        }

        // A status on the failure means something chose it, and its message was written to be
        // read, by a program. The API passes it on. A page does not: the message is in English
        // whatever the reader's language, so a page says the catalogue's words for a request that
        // could not be dealt with instead.
        if let Some(chosen) = failure.downcast_ref::<WithStatus>() {
            // A body that could not be read is the caller's mistake, as a broken rule is, and a
            // warning is for what somebody should look at. Programs that scan the site send a few
            // dozen of these in minutes, which buried the warnings worth reading. Named by the
            // prefix of the codes requests/body.rs refuses a body with.
            if let Some(code) = chosen.code.filter(|code| code.starts_with(UNREADABLE)) {
                log.write(
                    Severity::Info,
                    "Request could not be read",
                    details([("code", Value::from(code))]),
                );
            } else {
                // The whole failure is still written either way, so that its code is there for
                // whoever goes looking.
                let severity = if chosen.logged_as_information {
                    Severity::Info
                } else {
                    Severity::Warn
                };
                let mut err = written(failure);
                if let Some(code) = chosen.code {
                    err["code"] = Value::from(code);
                }
                if let Some(reason) = chosen.reason {
                    err["reason"] = Value::from(reason);
                }
                log.write(severity, "Request failed", details([("err", err)]));
            }
            if asked.wants_json() {
                let code = chosen.code.unwrap_or("Error");
                let said = Said {
                    code,
                    message: &chosen.message,
                    field: None,
                };
                let body = said_to(
                    asked,
                    &said,
                    json!({ "error": code, "message": chosen.message }),
                    Map::new(),
                );
                return json_answer(parts, chosen.status, &body);
            }
            let page = self.page(
                &parts.extensions,
                asked,
                "errors.sorry",
                Some(("errors.sorryDetail", &HashMap::new())),
                "",
            );
            return page_answer(parts, chosen.status, page);
        }

        self.the_servers_own(asked, failure, parts, log)
    }

    // Everything else is ours and stays ours. The reference goes to the log with the cause, and
    // to the caller without it.
    fn the_servers_own(
        &self,
        asked: &Asked,
        failure: &Failure,
        parts: Parts,
        log: &RequestLog,
    ) -> Response {
        let reference = Uuid::new_v4().to_string();
        log.write(
            Severity::Error,
            "Unhandled error",
            details([
                ("err", written(failure)),
                ("correlationId", Value::from(reference.as_str())),
            ]),
        );
        let told = told(asked, &parts.extensions);
        let failed = FailedRequest {
            method: &asked.method,
            path: &asked.path,
            extensions: &told,
        };
        self.given
            .error_report
            .tell(&failed, &reference, Arc::new(log.clone()));
        if asked.wants_json() {
            let body = if asked.public_api() {
                let mut body = api_error(
                    "Internal",
                    "The site failed. Give the reference to its administrator.",
                    None,
                );
                body["correlationId"] = Value::from(reference.as_str());
                body
            } else {
                json!({ "error": "Internal", "correlationId": reference })
            };
            return json_answer(parts, StatusCode::INTERNAL_SERVER_ERROR, &body);
        }
        // The administrator has been told and the log has the cause. What the reader can add is
        // what neither can hold: what they were doing. The message is a link and not a form
        // because the site has nowhere to keep a reply and the reader's own mail program already
        // knows who they are.
        let speaking = speaking_of(&parts.extensions);
        let site_name = site_name_of(&parts.extensions);
        let subject = speaking.say(
            "errors.messageSubject",
            &HashMap::from([("reference", reference.as_str()), ("siteName", site_name)]),
        );
        let body = speaking.say("errors.messageBody", &HashMap::new());
        let message = format!(
            "mailto:{}?subject={}&body={}",
            self.given.administrator,
            encode_uri_component(&subject),
            encode_uri_component(&body)
        );
        let more = format!(
            r#"
          <p>{}</p>
          <p><a href="{}">{}</a></p>"#,
            escape(&speaking.say("errors.recorded", &HashMap::new())),
            escape(&message),
            escape(&speaking.say("errors.message", &HashMap::new())),
        );
        let page = self.page(
            &parts.extensions,
            asked,
            "errors.failed",
            Some((
                "errors.reference",
                &HashMap::from([("reference", reference.as_str())]),
            )),
            &more,
        );
        page_answer(parts, StatusCode::INTERNAL_SERVER_ERROR, page)
    }
}
