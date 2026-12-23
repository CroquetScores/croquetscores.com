//! What is in each tournament, as `read_models/tournament_contents.rs` keeps it: what each of
//! its competitions is called and is, and how it is played, written to the row the tournaments'
//! read model has made of it.

use crate::database::batching_connection::Value;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_domain::events::Event;
use croquetscores_domain::events::{Maybe, Number};
use croquetscores_domain::tournaments::orders::ORDER_STEP;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::test_group::TestGroup;

use super::TournamentContents;

// The table of competitions keeps its moment in the tournaments' read model.
const COMPETITION_MOVED: &str = "update competitions set position = $2 where competition_id = $1";

// Kept as the domain writes it, which is not always as the event wrote it, so that the name a
// page shows and its slug are what the tournament says they are.
fn group_name(group: Option<&str>) -> Result<Option<String>, Failure> {
    let Some(group) = group else {
        return Ok(None);
    };
    Ok(TestGroup::new(group)
        .map_err(as_refusal)?
        .map(|group| group.as_str().to_owned()))
}

fn competition_name(name: &str) -> Result<String, Failure> {
    Ok(CompetitionName::new(name).map_err(as_refusal)?.to_string())
}

// An order as the table keeps it: a whole number, which an event may write as 15000.0. A
// fraction is refused, as the table refuses it, and as the competitions' games refuse one,
// rather than cut to the order of another.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the order is whole, checked first; one past what the table holds stops at its end"
)]
pub(super) fn position(order: &Number) -> Result<i64, Failure> {
    order
        .as_i64()
        .or_else(|| {
            order
                .as_f64()
                .filter(|order| order.fract() == 0.0)
                .map(|order| order as i64)
        })
        .ok_or_else(|| format!("{order} is not a whole order.").into())
}

// A count as the table keeps it: whole, and small, since a count of games or hoops is. One that is
// neither is not rounded or cut to fit, since it would say a different rule from the one written.
fn count(written: &Number) -> Result<i32, Failure> {
    written
        .as_i64()
        .and_then(|count| i32::try_from(count).ok())
        .ok_or_else(|| format!("{written} is not a count.").into())
}

// What a competition is played as, which every event that adds or updates one says.
// A competition made each kind, emptied of the shape of every other kind before its own is written
// (`project_rules`). A Swiss keeps no best-of, as one added keeps none.
const MADE_BLOCK: &str = "update competitions
    set name = $2, kind = $3, draw_places = null, draw_rounds = null, placed_by_order = null
  where competition_id = $1";

const MADE_KNOCKOUT: &str = "update competitions
    set name = $2, kind = $3, best_of = null, rounds = null, tie_break = null
  where competition_id = $1";

const MADE_SWISS: &str = "update competitions
    set name = $2, kind = $3, best_of = null, rounds = null, tie_break = null,
        draw_places = null, draw_rounds = null, placed_by_order = null
  where competition_id = $1";

struct Rules<'a> {
    pub(super) competition: &'a str,
    maximum_hoops: &'a Maybe<Number>,
    advantage: Option<bool>,
}

impl TournamentContents {
    // Written to the row of the competition the tournaments' read model made, and never inserted
    // here, so that a competition is kept once whichever read model of it is told first.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    pub(super) async fn project_competitions(&self, event: &Event) -> Result<(), Failure> {
        match event {
            Event::BlockAdded(added) => {
                self.competition_added(
                    &added.competition_id,
                    &added.name,
                    "block",
                    &added.slug,
                    &added.order,
                )
                .await?;
            }
            Event::KnockoutAdded(added) => {
                self.competition_added(
                    &added.competition_id,
                    &added.name,
                    "knockout",
                    &added.slug,
                    &added.order,
                )
                .await?;
            }
            Event::SwissAdded(added) => {
                self.competition_added(
                    &added.competition_id,
                    &added.name,
                    "swiss",
                    &added.slug,
                    &added.order,
                )
                .await?;
            }
            // A test is called by its teams' short names as they are now, which the view of the
            // competitions' names makes, so it keeps no name of its own.
            Event::TestAdded(added) => {
                self.competition_written(
                    "update competitions
                            set name = null, kind = 'test', slug = $4, position = $5,
                                first_team_id = $2, second_team_id = $3, group_name = $6
                          where competition_id = $1",
                    &[
                        (&added.competition_id).into(),
                        (&added.first_team_id).into(),
                        (&added.second_team_id).into(),
                        (&added.slug).into(),
                        position(&added.order)?.into(),
                        group_name(added.group.as_deref())?.into(),
                    ],
                )
                .await?;
            }
            Event::BlockUpdated(updated) => {
                self.competition_renamed(&updated.competition_id, &updated.name)
                    .await?;
            }
            Event::KnockoutUpdated(updated) => {
                self.competition_renamed(&updated.competition_id, &updated.name)
                    .await?;
            }
            Event::SwissUpdated(updated) => {
                self.competition_renamed(&updated.competition_id, &updated.name)
                    .await?;
            }
            // A competition made another kind keeps its slug and its place, and nothing of the
            // shape of the kind it was: what the kind it is made does not say is left empty, as it
            // is of a competition added as that kind.
            Event::CompetitionMadeBlock(made) => {
                self.competition_made(&made.competition_id, &made.name, "block", MADE_BLOCK)
                    .await?;
            }
            Event::CompetitionMadeKnockout(made) => {
                self.competition_made(&made.competition_id, &made.name, "knockout", MADE_KNOCKOUT)
                    .await?;
            }
            Event::CompetitionMadeSwiss(made) => {
                self.competition_made(&made.competition_id, &made.name, "swiss", MADE_SWISS)
                    .await?;
            }
            Event::TestUpdated(updated) => {
                self.competition_written(
                    "update competitions
                            set first_team_id = $2, second_team_id = $3, group_name = $4
                          where competition_id = $1",
                    &[
                        (&updated.competition_id).into(),
                        (&updated.first_team_id).into(),
                        (&updated.second_team_id).into(),
                        group_name(updated.group.as_deref())?.into(),
                    ],
                )
                .await?;
            }
            // An archived competition is given a number after its name, so that the name can be
            // used again, and goes after the rest.
            Event::CompetitionArchived(archived) => {
                self.competition_written(
                    "update competitions set position = $2, name = coalesce($3, name)
                          where competition_id = $1",
                    &[
                        (&archived.competition_id).into(),
                        position(&archived.order)?.into(),
                        archived
                            .name
                            .as_deref()
                            .map(competition_name)
                            .transpose()?
                            .into(),
                    ],
                )
                .await?;
            }
            Event::CompetitionMoved(moved) => {
                self.competition_written(
                    COMPETITION_MOVED,
                    &[
                        (&moved.competition_id).into(),
                        position(&moved.order)?.into(),
                    ],
                )
                .await?;
            }
            Event::CompetitionsSpacedOut(spaced) => {
                for (place, competition) in (1..).zip(&spaced.competition_ids) {
                    self.competition_written(
                        COMPETITION_MOVED,
                        &[competition.into(), (place * ORDER_STEP).into()],
                    )
                    .await?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    // What a competition is played as: the most hoops a game is played to, and Advantage Golf
    // Croquet, which every competition says; what each match is the best of, which a block and a
    // test say; a block's rounds and tie break, which its placings are worked out by; a knockout's
    // draw; and how many matches a test is expected to have.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    pub(super) async fn project_rules(&self, event: &Event) -> Result<(), Failure> {
        let (rules, best_of) = match event {
            Event::BlockAdded(added) => {
                self.block_rules(&added.competition_id, &added.rounds, &added.tie_break)
                    .await?;
                (
                    Rules {
                        competition: &added.competition_id,
                        maximum_hoops: &added.maximum_hoops,
                        advantage: added.advantage,
                    },
                    Some(&added.best_of),
                )
            }
            Event::BlockUpdated(updated) => {
                self.block_rules(&updated.competition_id, &updated.rounds, &updated.tie_break)
                    .await?;
                (
                    Rules {
                        competition: &updated.competition_id,
                        maximum_hoops: &updated.maximum_hoops,
                        advantage: updated.advantage,
                    },
                    Some(&updated.best_of),
                )
            }
            Event::KnockoutAdded(added) => {
                self.draw_kept(
                    &added.competition_id,
                    &added.places,
                    &added.rounds,
                    Some(added.losers_of_competition_id.is_some()),
                )
                .await?;
                (
                    Rules {
                        competition: &added.competition_id,
                        maximum_hoops: &added.maximum_hoops,
                        advantage: added.advantage,
                    },
                    None,
                )
            }
            Event::KnockoutUpdated(updated) => {
                self.draw_kept(
                    &updated.competition_id,
                    &updated.places,
                    &updated.rounds,
                    None,
                )
                .await?;
                (
                    Rules {
                        competition: &updated.competition_id,
                        maximum_hoops: &updated.maximum_hoops,
                        advantage: updated.advantage,
                    },
                    None,
                )
            }
            Event::SwissAdded(added) => (
                Rules {
                    competition: &added.competition_id,
                    maximum_hoops: &added.maximum_hoops,
                    advantage: added.advantage,
                },
                None,
            ),
            Event::SwissUpdated(updated) => (
                Rules {
                    competition: &updated.competition_id,
                    maximum_hoops: &updated.maximum_hoops,
                    advantage: updated.advantage,
                },
                None,
            ),
            Event::CompetitionMadeBlock(made) => {
                self.block_rules(&made.competition_id, &made.rounds, &made.tie_break)
                    .await?;
                (
                    Rules {
                        competition: &made.competition_id,
                        maximum_hoops: &made.maximum_hoops,
                        advantage: Some(made.advantage),
                    },
                    Some(&made.best_of),
                )
            }
            // Taking nobody's losers, since only a knockout added as a losers knockout does.
            Event::CompetitionMadeKnockout(made) => {
                self.draw_kept(
                    &made.competition_id,
                    &made.places,
                    &made.rounds,
                    Some(false),
                )
                .await?;
                (
                    Rules {
                        competition: &made.competition_id,
                        maximum_hoops: &made.maximum_hoops,
                        advantage: Some(made.advantage),
                    },
                    None,
                )
            }
            Event::CompetitionMadeSwiss(made) => (
                Rules {
                    competition: &made.competition_id,
                    maximum_hoops: &made.maximum_hoops,
                    advantage: Some(made.advantage),
                },
                None,
            ),
            Event::TestAdded(added) => {
                self.test_rules(&added.competition_id, &added.expected_matches)
                    .await?;
                (
                    Rules {
                        competition: &added.competition_id,
                        maximum_hoops: &added.maximum_hoops,
                        advantage: added.advantage,
                    },
                    Some(&added.best_of),
                )
            }
            Event::TestUpdated(updated) => {
                self.test_rules(&updated.competition_id, &updated.expected_matches)
                    .await?;
                (
                    Rules {
                        competition: &updated.competition_id,
                        maximum_hoops: &updated.maximum_hoops,
                        advantage: updated.advantage,
                    },
                    Some(&updated.best_of),
                )
            }
            _ => return Ok(()),
        };
        // Said as no most is kept as said, with no most; never said is left to the tournament's
        // sport, which the page knows and the table does not.
        let (maximum_hoops, said) = match rules.maximum_hoops {
            Maybe::Absent => (None, false),
            Maybe::Null => (None, true),
            Maybe::Value(most) => (Some(count(most)?), true),
        };
        self.competition_written(
            "update competitions
                    set maximum_hoops = $2, maximum_hoops_said = $3, advantage = $4,
                        best_of = coalesce($5, best_of)
                  where competition_id = $1",
            &[
                rules.competition.into(),
                maximum_hoops.into(),
                said.into(),
                rules.advantage.unwrap_or(false).into(),
                best_of.map(count).transpose()?.into(),
            ],
        )
        .await
    }

    async fn block_rules(
        &self,
        competition: &str,
        rounds: &Number,
        tie_break: &str,
    ) -> Result<(), Failure> {
        self.competition_written(
            "update competitions set rounds = $2, tie_break = $3 where competition_id = $1",
            &[competition.into(), count(rounds)?.into(), tie_break.into()],
        )
        .await
    }

    // A knockout's draw, which its matches are played out against: its places and what each round
    // is the best of, and, when it is added, whether its places are filled by order, as a losers
    // knockout's are, which an update does not change.
    async fn draw_kept(
        &self,
        competition: &str,
        places: &Number,
        rounds: &[Number],
        placed_by_order: Option<bool>,
    ) -> Result<(), Failure> {
        let rounds = rounds
            .iter()
            .map(count)
            .collect::<Result<Vec<i32>, Failure>>()?;
        self.competition_written(
            "update competitions
                    set draw_places = $2, draw_rounds = $3,
                        placed_by_order = coalesce($4, placed_by_order)
                  where competition_id = $1",
            &[
                competition.into(),
                count(places)?.into(),
                rounds.into(),
                placed_by_order.into(),
            ],
        )
        .await
    }

    async fn test_rules(
        &self,
        competition: &str,
        expected_matches: &Number,
    ) -> Result<(), Failure> {
        self.competition_written(
            "update competitions set expected_matches = $2 where competition_id = $1",
            &[competition.into(), count(expected_matches)?.into()],
        )
        .await
    }

    async fn competition_added(
        &self,
        competition: &str,
        name: &str,
        kind: &str,
        slug: &str,
        order: &Number,
    ) -> Result<(), Failure> {
        self.competition_written(
            "update competitions set name = $2, kind = $3, slug = $4, position = $5
                  where competition_id = $1",
            &[
                competition.into(),
                competition_name(name)?.into(),
                kind.into(),
                slug.into(),
                position(order)?.into(),
            ],
        )
        .await
    }

    // `sql` is one of `MADE_BLOCK`, `MADE_KNOCKOUT` and `MADE_SWISS`, given the competition, its
    // name and its kind, in that order.
    async fn competition_made(
        &self,
        competition: &str,
        name: &str,
        kind: &str,
        sql: &'static str,
    ) -> Result<(), Failure> {
        self.competition_written(
            sql,
            &[
                competition.into(),
                competition_name(name)?.into(),
                kind.into(),
            ],
        )
        .await
    }

    async fn competition_renamed(&self, competition: &str, name: &str) -> Result<(), Failure> {
        self.competition_written(
            "update competitions set name = $2 where competition_id = $1",
            &[competition.into(), competition_name(name)?.into()],
        )
        .await
    }

    // Writes what an event says of a competition to the row the tournaments' read model has made
    // of it, which is why that is projected first. A row that is not there says it was not, and is
    // not skipped in silence: the competition would never be shown, and nothing would say why.
    //
    // While the read models are made again the write is kept back, and a row that is not there is
    // said when it is sent.
    async fn competition_written(&self, sql: &str, values: &[Value]) -> Result<(), Failure> {
        self.unit_of_work
            .write_to_one_row(
                sql,
                values,
                Box::new(|| {
                    "A competition has no row to write to: TournamentContents is projected after Tournaments."
                        .into()
                }),
            )
            .await
    }
}
