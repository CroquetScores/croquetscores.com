//! The steps of the commentary's five features, start, change the title, add, edit and delete a
//! comment, carried out against `rust/crates/domain/src/tournaments/commentary.rs`. Not a harness
//! of cargo's: cucumber reads the features and calls these, and there are no tests besides (`AI.md`
//! section 1).
#[path = "../../support/aggregate_features.rs"]
mod aggregate_features;
#[path = "../../support/aggregate_steps.rs"]
mod aggregate_steps;
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::{CommentaryCommentAdded, CommentaryCommentEdited, Event};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{
    Comment, CommentId, CommentariesTaken, Commentary, CommentaryId, CommentaryState,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::comment_text::CommentText;
use croquetscores_domain::tournaments::value_objects::commentary_title::CommentaryTitle;
use croquetscores_domain::validation::Code;
use cucumber::{World, given, then, when};

use aggregate_steps::{Rebuildable, Scenario};

impl Rebuildable for CommentaryState {
    const CALLED: &'static str = "commentary";

    /// The commentary `stream` makes, or the code of what refused it.
    ///
    /// # Errors
    ///
    /// The code of what refused it, where the stream does not make a commentary.
    ///
    /// # Panics
    ///
    /// Where the domain panics on rebuilding it, which `Commentary::from_stream` says never happens
    /// in practice.
    fn from_stream(id: CommentaryId, stream: &[Event]) -> Result<Commentary, String> {
        Commentary::from_stream(id, stream).map_err(|refusal| refusal.code().to_owned())
    }
}

/// What a scenario says of a commentary and its stream, and the commentary it makes.
#[derive(Debug, Default, World)]
struct Commentaries {
    /// Who asks and when, the id the commentary is started as, its stream, the commentary, and
    /// what refused it.
    scenario: Scenario<CommentaryState>,
    // The tournament the scenario says the commentary is started on, or one made where it says
    // none: the same one every time it is asked.
    tournament: Option<TournamentId>,
    /// The id the scenario says the next comment added is added as, taken by it, so that an id said
    /// once is not said again by whatever comes after.
    comment_id: Option<CommentId>,
    /// What the scenario says the tournament's other commentaries have taken.
    taken: CommentariesTaken,
}

impl Commentaries {
    fn tournament(&mut self) -> TournamentId {
        self.tournament
            .get_or_insert_with(TournamentId::mint)
            .clone()
    }

    /// The commentary the scenario started or rebuilt.
    ///
    /// # Panics
    ///
    /// Where there is no commentary: none was started or rebuilt, or making it was refused.
    fn commentary(&self) -> &Commentary {
        self.scenario.made()
    }

    // Made inside what is asked, so that a title that could not be a commentary's is
    // refused as starting it would be.
    /// The commentary called `title` started by `by`, or the code of what refused it.
    ///
    /// # Panics
    ///
    /// Where the scenario named no moment; or where the domain panics on making the title or
    /// starting the commentary, which `CommentaryTitle::new` and `Commentary::start` say never
    /// happens in practice.
    fn started(&mut self, title: &str, by: &AccountId) -> Result<Commentary, String> {
        let title = title_from(title)?;
        let (id, tournament) = (self.scenario.id(), self.tournament());
        Commentary::start(id, &tournament, &title, &self.taken, by, self.scenario.at())
            .map_err(|refusal| refusal.code().to_owned())
    }

    /// The comment the commentary has that says `text`, by what it says, which is how a scenario
    /// names it, where it has one.
    ///
    /// # Panics
    ///
    /// Where there is no commentary.
    fn comment_found_saying(&self, text: &str) -> Option<&Comment> {
        self.commentary()
            .comments()
            .iter()
            .find(|comment| comment.text.as_str() == text)
    }

    /// The comment the commentary has that says `text`.
    ///
    /// # Panics
    ///
    /// Where there is no commentary, or it has no comment that says `text`.
    fn comment_saying(&self, text: &str) -> &Comment {
        self.comment_found_saying(text)
            .unwrap_or_else(|| panic!("no comment says {text:?}"))
    }
}

/// The commentary title `title` makes, or the code of the rule it breaks.
///
/// # Panics
///
/// Where the domain panics on making it, which `CommentaryTitle::new` says never happens in
/// practice.
fn title_from(title: &str) -> Result<CommentaryTitle, String> {
    CommentaryTitle::new(title).map_err(|refusal| refusal.code().as_str().to_owned())
}

fn text_from(text: &str) -> Result<CommentText, String> {
    CommentText::new(text).map_err(|refusal| refusal.code().as_str().to_owned())
}

// The stream ----------------------------------------------------------------

aggregate_steps::asking_steps!(Commentaries);

/// Names the id the commentary is started as.
///
/// # Panics
///
/// Where `written` is not a commentary's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the commentary id {string}")]
fn the_commentary_id(world: &mut Commentaries, written: String) {
    world.scenario.id = Some(CommentaryId::from_str(&written).expect("a commentary id"));
}

/// Names the id the next comment added is added as.
///
/// # Panics
///
/// Where `written` is not a comment's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment id {string}")]
fn the_comment_id(world: &mut Commentaries, written: String) {
    world.comment_id = Some(CommentId::from_str(&written).expect("a comment id"));
}

/// Names the tournament the commentary is started on.
///
/// # Panics
///
/// Where `written` is not a tournament's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the commentary is to be started on the tournament {string}")]
fn the_commentary_is_to_be_started_on(world: &mut Commentaries, written: String) {
    world.tournament = Some(TournamentId::from_str(&written).expect("a tournament id"));
}

// Said of whoever asks, after a stream may have been made by another: the account that
// asks is the one that is said last.
/// Names the account that asks.
///
/// # Panics
///
/// Where `written` is not an account's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it is asked for by {string}")]
fn it_is_asked_for_by(world: &mut Commentaries, written: String) {
    world.scenario.account = Some(AccountId::from_str(&written).expect("an account"));
}

#[given(expr = "the tournament's other commentaries are called {string}")]
fn the_tournaments_other_commentaries_are_called(world: &mut Commentaries, title: String) {
    world.taken.titles.push(title);
}

#[given(expr = "the tournament's other commentaries are found at {string}")]
fn the_tournaments_other_commentaries_are_found_at(world: &mut Commentaries, slug: String) {
    world.taken.slugs.push(slug);
}

/// Says the tournament's other commentaries are found at `first`, and at `first` followed by each
/// number from `-01` to `-99`.
///
/// # Panics
///
/// Where `last` is not `first` followed by `-99`, which is the only range this says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the tournament's other commentaries are found at every slug from {string} to {string}"
)]
fn the_tournaments_other_commentaries_are_found_at_every_slug(
    world: &mut Commentaries,
    first: String,
    last: String,
) {
    assert_eq!(
        last,
        format!("{first}-99"),
        "the range is one slug and its 99"
    );
    world.taken.slugs.push(first.clone());
    world
        .taken
        .slugs
        .extend((1..=99).map(|number| format!("{first}-{number:02}")));
}

/// Keeps in the stream the commentary called `title` being started.
///
/// # Panics
///
/// Where the scenario named no account, or starting the commentary is refused; or as `started`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a stream where the commentary {string} was started")]
fn a_stream_where_the_commentary_was_started(world: &mut Commentaries, title: String) {
    let by = world.scenario.by();
    let mut commentary = world
        .started(&title, &by)
        .expect("a commentary that can be started");
    world.scenario.stream.extend(commentary.hand_over());
}

/// Keeps in the stream a commentary called Day one being started by `written`.
///
/// # Panics
///
/// Where `written` is not an account's id, or starting the commentary is refused; or as `started`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a stream where a commentary was started by {string}")]
fn a_stream_where_a_commentary_was_started_by(world: &mut Commentaries, written: String) {
    let by = AccountId::from_str(&written).expect("an account");
    let mut commentary = world
        .started("Day one", &by)
        .expect("a commentary that can be started");
    world.scenario.stream.extend(commentary.hand_over());
}

/// Keeps in the stream the commentary's title being changed to `title`.
///
/// # Panics
///
/// Where `title` cannot be a commentary's title, or changing the title is refused; or as
/// `title_from` and `Scenario::happened` say.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the commentary's title was changed to {string}")]
fn the_commentarys_title_was_changed_to(world: &mut Commentaries, title: String) {
    let title = title_from(&title).expect("a title");
    world.scenario.happened(|commentary, by, at| {
        commentary
            .change_title(&title, &[], by, at)
            .expect("a change of title");
    });
}

/// Keeps in the stream the comment `text` being added.
///
/// # Panics
///
/// Where `text` cannot be a comment, or adding it is refused; or as `Scenario::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment {string} was added to it")]
fn the_comment_was_added_to_it(world: &mut Commentaries, text: String) {
    let (text, id) = (text_from(&text).expect("a comment"), CommentId::mint());
    world.scenario.happened(|commentary, by, at| {
        commentary
            .add_comment(&id, &text, by, at)
            .expect("an added comment");
    });
}

/// Keeps in the stream the comment `text` being added as the comment `id`.
///
/// # Panics
///
/// Where `text` cannot be a comment, `id` is not a comment's id, or adding it is refused; or as
/// `Scenario::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment {string} was added to it as {string}")]
fn the_comment_was_added_to_it_as(world: &mut Commentaries, text: String, id: String) {
    let (text, id) = (
        text_from(&text).expect("a comment"),
        CommentId::from_str(&id).expect("a comment id"),
    );
    world.scenario.happened(|commentary, by, at| {
        commentary
            .add_comment(&id, &text, by, at)
            .expect("an added comment");
    });
}

// The comment is named by what it said when it was added or edited to say it, which the
// stream holds even of a comment since deleted, so that a scenario can ask for one that is
// gone.
/// The id of the comment the stream says was added or edited to say `text`.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, or the id it holds of it is not a comment's
/// id.
fn id_of_the_comment_saying(world: &Commentaries, text: &str) -> CommentId {
    let said = world.scenario.stream.iter().find_map(|event| match event {
        Event::CommentaryCommentAdded(said) if said.text == text => Some(&said.comment_id),
        Event::CommentaryCommentEdited(said) if said.text == text => Some(&said.comment_id),
        _ => None,
    });
    let Some(id) = said else {
        panic!("no comment was ever said to say {text:?}");
    };
    CommentId::from_str(id).expect("a comment id")
}

// Kept as another thing might have kept it, which nothing asked of a commentary would have:
// the events are written into the stream as they are, without asking the commentary.
/// Keeps in the stream the comment `text` being added as `id`, as they are written.
///
/// # Panics
///
/// Where the scenario named no account or no moment.
#[given(expr = "the comment {string} was kept as added as {string}")]
fn the_comment_was_kept_as_added_as(world: &mut Commentaries, text: String, id: String) {
    world
        .scenario
        .stream
        .push(Event::CommentaryCommentAdded(CommentaryCommentAdded {
            created_by: world.scenario.by().to_string(),
            occurred_at: world.scenario.at().to_iso_string(),
            comment_id: id,
            text,
        }));
}

/// Keeps in the stream a comment nobody added being edited to say `text`.
///
/// # Panics
///
/// Where the scenario named no account or no moment.
#[given(expr = "a comment nobody added was kept as edited to {string}")]
fn a_comment_nobody_added_was_kept_as_edited_to(world: &mut Commentaries, text: String) {
    world
        .scenario
        .stream
        .push(Event::CommentaryCommentEdited(CommentaryCommentEdited {
            created_by: world.scenario.by().to_string(),
            occurred_at: world.scenario.at().to_iso_string(),
            comment_id: CommentId::mint().to_string(),
            text,
        }));
}

/// Keeps in the stream the comment `text` being edited to say `edited`.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, `edited` cannot be a comment, or editing it
/// is refused; or as `id_of_the_comment_saying` and `Scenario::happened` say.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment {string} was edited to {string}")]
fn the_comment_was_edited_to(world: &mut Commentaries, text: String, edited: String) {
    let id = id_of_the_comment_saying(world, &text);
    let edited = text_from(&edited).expect("a comment");
    world.scenario.happened(|commentary, by, at| {
        commentary
            .edit_comment(&id, &edited, by, at)
            .expect("an edited comment");
    });
}

/// Keeps in the stream the comment `text` being deleted.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, or deleting it is refused; or as
/// `id_of_the_comment_saying` and `Scenario::happened` say.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment {string} was deleted")]
fn the_comment_was_deleted(world: &mut Commentaries, text: String) {
    let id = id_of_the_comment_saying(world, &text);
    world.scenario.happened(|commentary, by, at| {
        commentary
            .delete_comment(&id, by, at)
            .expect("a deleted comment");
    });
}

/// A stream that does not begin by starting the commentary, so is not a commentary's.
///
/// # Panics
///
/// Where the scenario named no account or no moment.
#[given("a stream that begins with a comment being added")]
fn a_stream_that_begins_with_a_comment_being_added(world: &mut Commentaries) {
    world
        .scenario
        .stream
        .push(Event::CommentaryCommentAdded(CommentaryCommentAdded {
            created_by: world.scenario.by().to_string(),
            occurred_at: world.scenario.at().to_iso_string(),
            comment_id: CommentId::mint().to_string(),
            text: "Sam is two hoops up".to_owned(),
        }));
}

/// Says the stream holds nothing, as it does until something is kept in it.
///
/// # Panics
///
/// Where something has been kept in it.
#[expect(
    clippy::assert_is_empty,
    reason = "`assert_eq!` would change the step's failure message"
)]
#[given("a stream with nothing kept in it")]
fn a_stream_with_nothing_kept_in_it(world: &mut Commentaries) {
    assert!(world.scenario.stream.is_empty());
}

/// Writes `moment` over when the last thing kept happened.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary's.
#[given(expr = "the last thing kept has the moment {string}")]
fn the_last_thing_kept_has_the_moment(world: &mut Commentaries, moment: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.occurred_at = moment,
        Event::CommentaryTitleChanged(kept) => kept.occurred_at = moment,
        Event::CommentaryCommentAdded(kept) => kept.occurred_at = moment,
        Event::CommentaryCommentEdited(kept) => kept.occurred_at = moment,
        Event::CommentaryCommentDeleted(kept) => kept.occurred_at = moment,
        other => panic!("not a commentary's: {other:?}"),
    }
}

/// Writes `slug` over where the last thing kept says the commentary is found.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary being started.
#[given(expr = "the last thing kept has the slug {string}")]
fn the_last_thing_kept_has_the_slug(world: &mut Commentaries, slug: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.slug = slug,
        other => panic!("not a commentary being started: {other:?}"),
    }
}

/// Writes `title` over the title the last thing kept says.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary being started or its
/// title being changed.
#[given(expr = "the last thing kept has the title {string}")]
fn the_last_thing_kept_has_the_title(world: &mut Commentaries, title: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.title = title,
        Event::CommentaryTitleChanged(kept) => kept.title = title,
        other => panic!("not a commentary being started or its title changed: {other:?}"),
    }
}

/// Writes `tournament` over the tournament the last thing kept says.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary being started.
#[given(expr = "the last thing kept has the tournament {string}")]
fn the_last_thing_kept_has_the_tournament(world: &mut Commentaries, tournament: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.tournament_id = tournament,
        other => panic!("not a commentary being started: {other:?}"),
    }
}

/// Writes `writer` over the writer the last thing kept says.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a commentary being started.
#[given(expr = "the last thing kept has the writer {string}")]
fn the_last_thing_kept_has_the_writer(world: &mut Commentaries, writer: String) {
    match world.scenario.last_kept() {
        Event::CommentaryStarted(kept) => kept.writer = writer,
        other => panic!("not a commentary being started: {other:?}"),
    }
}

/// Writes `comment_id` over the comment the last thing kept is of.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a comment's.
#[given(expr = "the last thing kept has the comment id {string}")]
fn the_last_thing_kept_has_the_comment_id(world: &mut Commentaries, comment_id: String) {
    match world.scenario.last_kept() {
        Event::CommentaryCommentAdded(kept) => kept.comment_id = comment_id,
        Event::CommentaryCommentEdited(kept) => kept.comment_id = comment_id,
        Event::CommentaryCommentDeleted(kept) => kept.comment_id = comment_id,
        other => panic!("not a comment's: {other:?}"),
    }
}

/// Writes `text` over what the last thing kept says the comment says.
///
/// # Panics
///
/// Where nothing has been kept, or the last thing kept is not a comment being added or edited.
#[given(expr = "the last thing kept has the text {string}")]
fn the_last_thing_kept_has_the_text(world: &mut Commentaries, text: String) {
    match world.scenario.last_kept() {
        Event::CommentaryCommentAdded(kept) => kept.text = text,
        Event::CommentaryCommentEdited(kept) => kept.text = text,
        other => panic!("not a comment being added or edited: {other:?}"),
    }
}

/// Rebuilds the commentary from its stream, keeping what refuses it.
///
/// # Panics
///
/// As `Scenario::rebuilt` says.
#[given("the commentary is rebuilt from its stream")]
#[when("the commentary is rebuilt from its stream")]
fn the_commentary_is_rebuilt_from_its_stream(world: &mut Commentaries) {
    let made = world.scenario.rebuilt();
    world.scenario.keep(made);
}

// What it is asked ------------------------------------------------------------

/// Starts the commentary called `title`, keeping what refuses it.
///
/// # Panics
///
/// Where the scenario named no account; or as `started` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the commentary {string} is started")]
fn the_commentary_is_started(world: &mut Commentaries, title: String) {
    let by = world.scenario.by();
    let made = world.started(&title, &by);
    world.scenario.keep(made);
}

/// Changes the commentary's title to `title`.
///
/// # Panics
///
/// Where there is no commentary, or the scenario named no account or no moment, as `Scenario::ask`
/// says; or where the domain panics on making the title or changing it, which
/// `CommentaryTitle::new` and `Commentary::change_title` say never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the commentary's title is changed to {string}")]
fn the_commentarys_title_is_changed_to(world: &mut Commentaries, title: String) {
    let others = &world.taken.titles;
    world.scenario.ask(|commentary, by, at| {
        let title = title_from(&title)?;
        commentary
            .change_title(&title, others, by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

/// Adds the comment `text`, as the id the scenario named or a new one.
///
/// # Panics
///
/// Where there is no commentary, or the scenario named no account or no moment, as `Scenario::ask`
/// says; or where the domain panics on adding the comment, which `Commentary::add_comment` says
/// never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment {string} is added")]
fn the_comment_is_added(world: &mut Commentaries, text: String) {
    let id = world.comment_id.take().unwrap_or_else(CommentId::mint);
    world.scenario.ask(|commentary, by, at| {
        let text = text_from(&text)?;
        commentary
            .add_comment(&id, &text, by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

/// Edits the comment `id` to say `edited`.
///
/// # Panics
///
/// Where there is no commentary, or the scenario named no account or no moment, as `Scenario::ask`
/// says; or where the domain panics on editing the comment, which `Commentary::edit_comment` says
/// never happens in practice.
fn edit(world: &mut Commentaries, id: &CommentId, edited: &str) {
    world.scenario.ask(|commentary, by, at| {
        let edited = text_from(edited)?;
        commentary
            .edit_comment(id, &edited, by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

/// Edits the comment `text` to say `edited`.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, as `id_of_the_comment_saying` says; or as
/// `edit` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment {string} is edited to {string}")]
fn the_comment_is_edited_to(world: &mut Commentaries, text: String, edited: String) {
    let id = id_of_the_comment_saying(world, &text);
    edit(world, &id, &edited);
}

/// Edits the comment known by `id` to say `edited`.
///
/// # Panics
///
/// Where `id` is not a comment's id; or as `edit` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment known by {string} is edited to {string}")]
fn the_comment_known_by_is_edited_to(world: &mut Commentaries, id: String, edited: String) {
    let id = CommentId::from_str(&id).expect("a comment id");
    edit(world, &id, &edited);
}

/// Deletes the comment `id`.
///
/// # Panics
///
/// Where there is no commentary, or the scenario named no account or no moment, as `Scenario::ask`
/// says; or where the domain panics on deleting the comment, which `Commentary::delete_comment`
/// says never happens in practice.
fn delete(world: &mut Commentaries, id: &CommentId) {
    world.scenario.ask(|commentary, by, at| {
        commentary
            .delete_comment(id, by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

/// Deletes the comment `text`.
///
/// # Panics
///
/// Where the stream never says a comment says `text`, as `id_of_the_comment_saying` says; or as
/// `delete` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment {string} is deleted")]
fn the_comment_is_deleted(world: &mut Commentaries, text: String) {
    let id = id_of_the_comment_saying(world, &text);
    delete(world, &id);
}

/// Deletes the comment known by `id`.
///
/// # Panics
///
/// Where `id` is not a comment's id; or as `delete` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the comment known by {string} is deleted")]
fn the_comment_known_by_is_deleted(world: &mut Commentaries, id: String) {
    let id = CommentId::from_str(&id).expect("a comment id");
    delete(world, &id);
}

// What it recorded, and what it is ---------------------------------------------

/// Checks the commentary has recorded `count` events.
///
/// # Panics
///
/// Where there is no commentary, or it has recorded some other number of events.
#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Commentaries, count: usize) {
    assert_eq!(world.commentary().recorded().len(), count);
}

/// Checks the first thing the commentary recorded is its being started.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not its being started.
#[then("the first thing it recorded is a commentary being started")]
fn the_first_thing_it_recorded_is_being_started(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryStarted(_)));
}

/// Checks the first thing the commentary recorded is its title being changed.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not its title being changed.
#[then("the first thing it recorded is a commentary's title being changed")]
fn the_first_thing_it_recorded_is_a_title_being_changed(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryTitleChanged(_)));
}

/// Checks the first thing the commentary recorded is a comment being added.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not a comment being added.
#[then("the first thing it recorded is a comment being added")]
fn the_first_thing_it_recorded_is_a_comment_being_added(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryCommentAdded(_)));
}

/// Checks the first thing the commentary recorded is a comment being edited.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not a comment being edited.
#[then("the first thing it recorded is a comment being edited")]
fn the_first_thing_it_recorded_is_a_comment_being_edited(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryCommentEdited(_)));
}

/// Checks the first thing the commentary recorded is a comment being deleted.
///
/// # Panics
///
/// Where there is no commentary, or the first thing it recorded is not a comment being deleted.
#[then("the first thing it recorded is a comment being deleted")]
fn the_first_thing_it_recorded_is_a_comment_being_deleted(world: &mut Commentaries) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::CommentaryCommentDeleted(_)));
}

/// Checks the commentary is known by `id`.
///
/// # Panics
///
/// Where there is no commentary, or it is not known by `id`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary is known by {string}")]
fn the_commentary_is_known_by(world: &mut Commentaries, id: String) {
    assert_eq!(world.commentary().id().value(), id);
}

/// Checks the commentary is on the tournament `id`.
///
/// # Panics
///
/// Where there is no commentary, or it is on another tournament.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary is on the tournament {string}")]
fn the_commentary_is_on_the_tournament(world: &mut Commentaries, id: String) {
    assert_eq!(world.commentary().tournament().value(), id);
}

/// Checks the commentary is called `title`.
///
/// # Panics
///
/// Where there is no commentary, or it is not called `title`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary is called {string}")]
fn the_commentary_is_called(world: &mut Commentaries, title: String) {
    assert_eq!(world.commentary().title().as_str(), title);
}

/// Checks the commentary's writer is `account`.
///
/// # Panics
///
/// Where there is no commentary, or its writer is another account.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's writer is {string}")]
fn the_commentarys_writer_is(world: &mut Commentaries, account: String) {
    assert_eq!(world.commentary().writer().to_string(), account);
}

/// Checks the commentary is found at `slug`.
///
/// # Panics
///
/// Where there is no commentary, or it is not found at `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary is found at {string}")]
fn the_commentary_is_found_at(world: &mut Commentaries, slug: String) {
    assert_eq!(world.commentary().slug().as_str(), slug);
}

/// Checks the commentary has no comments.
///
/// # Panics
///
/// Where there is no commentary, or it has a comment.
#[then("the commentary has no comments")]
fn the_commentary_has_no_comments(world: &mut Commentaries) {
    assert!(world.commentary().comments().is_empty());
}

/// Checks the commentary has a comment that says `text`.
///
/// # Panics
///
/// Where there is no commentary, or it has no comment that says `text`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary has the comment {string}")]
fn the_commentary_has_the_comment(world: &mut Commentaries, text: String) {
    assert!(
        world.comment_found_saying(&text).is_some(),
        "no comment says {text:?}"
    );
}

/// Checks the commentary has no comment that says `text`.
///
/// # Panics
///
/// Where there is no commentary, or it has a comment that says `text`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary does not have the comment {string}")]
fn the_commentary_does_not_have_the_comment(world: &mut Commentaries, text: String) {
    assert!(world.comment_found_saying(&text).is_none());
}

/// Checks the commentary's comment that says `text` is known by `id`.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment is not known
/// by `id`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} is known by {string}")]
fn the_commentarys_comment_is_known_by(world: &mut Commentaries, text: String, id: String) {
    assert_eq!(world.comment_saying(&text).id.value(), id);
}

/// Checks the commentary's comment that says `text` was written at `moment`.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment was not
/// written at `moment`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} was written at {string}")]
fn the_commentarys_comment_was_written_at(world: &mut Commentaries, text: String, moment: String) {
    assert_eq!(
        world.comment_saying(&text).written_at.to_iso_string(),
        moment
    );
}

/// Checks the commentary's comment that says `text` has not been edited.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment has been
/// edited.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} has not been edited")]
fn the_commentarys_comment_has_not_been_edited(world: &mut Commentaries, text: String) {
    assert!(world.comment_saying(&text).last_edited_at.is_none());
}

/// Checks the commentary's comment that says `text` has been edited.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment has not been
/// edited.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} has been edited")]
fn the_commentarys_comment_has_been_edited(world: &mut Commentaries, text: String) {
    assert!(world.comment_saying(&text).last_edited_at.is_some());
}

/// Checks the commentary's comment that says `text` was last edited at `moment`.
///
/// # Panics
///
/// Where there is no commentary, it has no comment that says `text`, or that comment was not last
/// edited at `moment`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's comment {string} was last edited at {string}")]
fn the_commentarys_comment_was_last_edited_at(
    world: &mut Commentaries,
    text: String,
    moment: String,
) {
    assert_eq!(
        world
            .comment_saying(&text)
            .last_edited_at
            .map(ReadOnlyDate::to_iso_string),
        Some(moment)
    );
}

/// Checks the commentary's first comment says `text`.
///
/// # Panics
///
/// Where there is no commentary, it has no comments, or its first comment does not say `text`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's first comment is {string}")]
fn the_commentarys_first_comment_is(world: &mut Commentaries, text: String) {
    assert_eq!(world.commentary().comments()[0].text.as_str(), text);
}

/// Checks the commentary's second comment says `text`.
///
/// # Panics
///
/// Where there is no commentary, it has fewer than two comments, or its second comment does not say
/// `text`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary's second comment is {string}")]
fn the_commentarys_second_comment_is(world: &mut Commentaries, text: String) {
    assert_eq!(world.commentary().comments()[1].text.as_str(), text);
}

// A refusal is of a title or a comment when one is made that could not be a commentary's,
// and of the commentary when it will not do what it is asked: the scenario says which in
// its words, and either way it is a code.
/// Checks what was asked was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused for breaking a rule other than `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Commentaries, code: String) {
    assert_eq!(world.scenario.refusal.as_deref(), Some(code.as_str()));
}

/// Checks the last thing asked was not refused.
///
/// # Panics
///
/// Where it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Commentaries) {
    assert_eq!(world.scenario.refusal, None);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. The features run are the
    // aggregate's, as `aggregate_features` chooses them.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/commentary"
    );
    futures::executor::block_on(
        Commentaries::cucumber()
            .fail_on_skipped()
            .filter_run_and_exit(features, |feature, _, _| {
                feature
                    .path
                    .as_deref()
                    .is_some_and(|path| aggregate_features::is_the_aggregates(path, file!()))
            }),
    );
}
