//! The pages of a reader's API keys, in `public/accounts/api_keys.rs`: the form a key is added
//! with, and the limits it asks for.

use crate::languages::page_words::Speaking;
use crate::page::dialog::{Dialog, Field, Kind, OnlyWhen, SelectOption};
use crate::page::form::Typed;
use croquetscores_application::operations::tournaments::websites::tournaments_named::TournamentNamed;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use std::collections::HashMap;

use super::ADD_API_KEY_PATH;

pub(super) fn said(speaking: &Speaking<'_>, key: &str) -> String {
    speaking.say(key, &HashMap::new())
}

// A tournament as a key's row names it: its year tells those of one name apart.
pub(super) fn tournament_words(each: &TournamentNamed) -> String {
    format!("{} ({})", each.name, each.year)
}

fn field(name: &str, label: String, kind: Kind, only_when: Option<OnlyWhen>) -> Field {
    Field {
        name: name.to_owned(),
        label,
        kind,
        autocomplete: "off".to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when,
    }
}

// What a key is limited to is said in four steps, each narrowing the last: all tournaments or one,
// and of one its year, its sport and then its name. The name is finished from the tournaments the
// site has for that year and sport, asked of it as the reader types (`suggesting`), and has to be
// the name of one when the key is made: it is how a reader finds a tournament among many, and not
// an id they would never know.
fn limit_fields(speaking: &Speaking<'_>, typed: &Typed, years: &[i32]) -> Vec<Field> {
    // Where the site has no tournament there is nothing to limit a key to, and a choice of all or
    // one, where there is only all, is a question with one answer.
    let Some(newest) = years.first() else {
        return Vec::new();
    };
    let only_when = || {
        Some(OnlyWhen {
            field: "limit".to_owned(),
            value: "one".to_owned(),
        })
    };
    let option = |value: &str, label: String| SelectOption {
        value: value.to_owned(),
        label,
    };
    vec![
        field(
            "limit",
            said(speaking, "apiKeys.new.limit"),
            Kind::Radio {
                options: vec![
                    option("all", said(speaking, "apiKeys.new.limitAll")),
                    option("one", said(speaking, "apiKeys.new.limitOne")),
                ],
                value: Some(
                    typed
                        .get("limit")
                        .cloned()
                        .unwrap_or_else(|| "all".to_owned()),
                ),
            },
            None,
        ),
        field(
            "year",
            said(speaking, "apiKeys.new.year"),
            Kind::Select {
                options: years
                    .iter()
                    .map(|year| option(&year.to_string(), year.to_string()))
                    .collect(),
                // The newest year is what is chosen at first, as the first sport is.
                value: Some(
                    typed
                        .get("year")
                        .cloned()
                        .unwrap_or_else(|| newest.to_string()),
                ),
            },
            only_when(),
        ),
        field(
            "sport",
            said(speaking, "apiKeys.new.sport"),
            Kind::Select {
                options: Sport::ALL
                    .iter()
                    .map(|sport| {
                        let words = format!("sport.{}", sport.code());
                        let label = if speaking.knows(&words) {
                            said(speaking, &words)
                        } else {
                            sport.code().to_owned()
                        };
                        option(sport.code(), label)
                    })
                    .collect(),
                value: typed
                    .get("sport")
                    .cloned()
                    .or_else(|| Sport::ALL.first().map(|sport| sport.code().to_owned())),
            },
            only_when(),
        ),
        field(
            "tournamentName",
            said(speaking, "apiKeys.new.tournamentName"),
            Kind::Text {
                value: typed.get("tournamentName").cloned(),
                // Empty where the page is drawn: the script fills it from the site as the reader
                // types.
                suggestions: Some(Vec::new()),
            },
            only_when(),
        ),
    ]
}

// Over the list, the form says so, so that a refusal is answered over the list again and not by a
// page of its own that the reader never asked for.
pub(super) fn form_for(
    speaking: &Speaking<'_>,
    typed: &Typed,
    over_list: bool,
    years: &[i32],
) -> Dialog {
    let mut fields = vec![
        field(
            "label",
            said(speaking, "apiKeys.new.label"),
            Kind::Text {
                value: typed.get("label").cloned(),
                suggestions: None,
            },
            None,
        ),
        field(
            "write",
            said(speaking, "apiKeys.new.write"),
            Kind::Checkbox {
                checked: typed.contains_key("write"),
                link: None,
            },
            None,
        ),
    ];
    // The three that say which tournament are shown only where one is chosen.
    fields.extend(limit_fields(speaking, typed, years));
    Dialog {
        title: said(speaking, "apiKeys.new.title"),
        action: ADD_API_KEY_PATH.to_owned(),
        fields,
        submit: said(speaking, "apiKeys.new.submit"),
        elsewhere: Vec::new(),
        hidden: if over_list {
            vec![("over".to_owned(), "list".to_owned())]
        } else {
            Vec::new()
        },
        notice: None,
        problems: None,
        alternative: None,
    }
}
