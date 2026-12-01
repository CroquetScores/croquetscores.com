// The steps of the manager note's three features, add, edit and delete, carried out
// against rust/crates/domain/src/tournaments/manager_note.rs. Not a harness of cargo's:
// cucumber reads the features and calls these, and there are no tests besides (AI.md
// section 1).
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::common::read_only_date::ReadOnlyDate;
use croquetscores_domain::common::validation::Code;
use croquetscores_domain::events::{Event, ManagerNoteDeleted};
use croquetscores_domain::tournaments::manager_note::ManagerNote;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::manager_note_description::ManagerNoteDescription;
use croquetscores_domain::tournaments::value_objects::manager_note_title::ManagerNoteTitle;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Notes {
    account: Option<AccountId>,
    moment: Option<ReadOnlyDate>,
    // The id the scenario says the note is added as, or one made where it says none, and
    // the tournament it is added to, likewise: the same one every time it is asked.
    note_id: Option<ManagerNoteId>,
    tournament: Option<TournamentId>,
    // What the next note added or edited is to say, taken by it, so that a description
    // said once is not said again by whatever comes after.
    description: Option<String>,
    // The slugs the scenario says the tournament's other notes have.
    taken: Vec<String>,
    // What the note's stream already holds, and the note rebuilt from it.
    stream: Vec<Event>,
    note: Option<ManagerNote>,
    // The code of what refused it, which is a title's or a description's or the note's.
    refusal: Option<String>,
}

impl Notes {
    fn by(&self) -> AccountId {
        self.account.clone().expect("no account has been named")
    }

    fn at(&self) -> ReadOnlyDate {
        self.moment.expect("no moment has been named")
    }

    fn note_id(&mut self) -> ManagerNoteId {
        self.note_id.get_or_insert_with(ManagerNoteId::mint).clone()
    }

    fn tournament(&mut self) -> TournamentId {
        self.tournament
            .get_or_insert_with(TournamentId::mint)
            .clone()
    }

    fn note(&self) -> &ManagerNote {
        self.note
            .as_ref()
            .unwrap_or_else(|| panic!("there is no note: {:?}", self.refusal))
    }

    fn rebuilt(&mut self) -> Result<ManagerNote, String> {
        let id = self.note_id();
        ManagerNote::from_stream(id, &self.stream).map_err(|refusal| refusal.code().to_owned())
    }

    // Made inside what is asked, so that a title or a description that could not be a
    // note's is refused as adding it would be.
    fn added(&mut self, title: &str) -> Result<ManagerNote, String> {
        let said = self.description.take().unwrap_or_default();
        let (title, description) = title_and_description(title, &said)?;
        let (id, tournament) = (self.note_id(), self.tournament());
        Ok(ManagerNote::add(
            id,
            &tournament,
            &title,
            description.as_ref(),
            &self.taken,
            &self.by(),
            self.at(),
        ))
    }

    fn keep(&mut self, made: Result<ManagerNote, String>) {
        match made {
            Ok(note) => self.note = Some(note),
            Err(code) => self.refusal = Some(code),
        }
    }
}

fn title_and_description(
    title: &str,
    description: &str,
) -> Result<(ManagerNoteTitle, Option<ManagerNoteDescription>), String> {
    let title =
        ManagerNoteTitle::from(title).map_err(|refusal| refusal.code().as_str().to_owned())?;
    let description = ManagerNoteDescription::from(description)
        .map_err(|refusal| refusal.code().as_str().to_owned())?;
    Ok((title, description))
}

// The stream ----------------------------------------------------------------

#[given(expr = "the account {string}")]
fn the_account(world: &mut Notes, written: String) {
    world.account = Some(AccountId::read(&written).expect("an account"));
}

#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Notes, count: i64) {
    world.moment = Some(ReadOnlyDate::from_millis(count).expect("a moment"));
}

#[given(expr = "the manager note id {string}")]
fn the_manager_note_id(world: &mut Notes, written: String) {
    world.note_id = Some(ManagerNoteId::read(&written).expect("a manager note id"));
}

#[given(expr = "the manager note is to be added to the tournament {string}")]
fn the_manager_note_is_to_be_added_to(world: &mut Notes, written: String) {
    world.tournament = Some(TournamentId::read(&written).expect("a tournament id"));
}

#[given(expr = "the tournament's other notes are found at {string}")]
fn the_tournaments_other_notes_are_found_at(world: &mut Notes, slug: String) {
    world.taken.push(slug);
}

#[given(expr = "a stream where the manager note {string} was added")]
fn a_stream_where_the_manager_note_was_added(world: &mut Notes, title: String) {
    let mut note = world.added(&title).expect("a note that can be added");
    world.stream.extend(note.hand_over());
}

#[given(expr = "the manager note is to say {string}")]
fn the_manager_note_is_to_say(world: &mut Notes, description: String) {
    world.description = Some(description);
}

// What happened to the note after everything its stream holds already: done to the note
// the stream leaves, so that it records what a note would have.
fn happened(world: &mut Notes, happening: impl FnOnce(&mut ManagerNote, &AccountId, ReadOnlyDate)) {
    let mut note = world.rebuilt().expect("a stream that makes a note");
    let (by, at) = (world.by(), world.at());
    happening(&mut note, &by, at);
    world.stream.extend(note.hand_over());
}

#[given(expr = "the manager note was edited to {string}")]
fn the_manager_note_was_edited_to(world: &mut Notes, title: String) {
    let said = world.description.take().unwrap_or_default();
    let (title, description) =
        title_and_description(&title, &said).expect("a title and a description");
    happened(world, |note, by, at| {
        note.edit(&title, description.as_ref(), by, at)
            .expect("an edit");
    });
}

#[given("the manager note was deleted")]
fn the_manager_note_was_deleted(world: &mut Notes) {
    happened(world, |note, by, at| {
        note.delete(by, at).expect("a deletion")
    });
}

// A stream that does not begin by adding the note, so is not a note's.
#[given("a stream that begins with the manager note being deleted")]
fn a_stream_that_begins_with_the_manager_note_being_deleted(world: &mut Notes) {
    world
        .stream
        .push(Event::ManagerNoteDeleted(ManagerNoteDeleted {
            created_by: world.by().to_string(),
            occurred_at: world.at().to_iso_string(),
        }));
}

// What was kept, written over after the fact, so that a stream is one the old site would
// have refused. Said of the last thing kept, which is what the scenario has just made.
fn last_kept(world: &mut Notes) -> &mut Event {
    world.stream.last_mut().expect("nothing has been kept")
}

#[given(expr = "the last thing kept has the moment {string}")]
fn the_last_thing_kept_has_the_moment(world: &mut Notes, moment: String) {
    match last_kept(world) {
        Event::ManagerNoteAdded(kept) => kept.occurred_at = moment,
        Event::ManagerNoteEdited(kept) => kept.occurred_at = moment,
        Event::ManagerNoteDeleted(kept) => kept.occurred_at = moment,
        other => panic!("not a manager note's: {other:?}"),
    }
}

#[given(expr = "the last thing kept has the slug {string}")]
fn the_last_thing_kept_has_the_slug(world: &mut Notes, slug: String) {
    match last_kept(world) {
        Event::ManagerNoteAdded(kept) => kept.slug = slug,
        other => panic!("not a note being added: {other:?}"),
    }
}

#[given(expr = "the last thing kept has the title {string}")]
fn the_last_thing_kept_has_the_title(world: &mut Notes, title: String) {
    match last_kept(world) {
        Event::ManagerNoteAdded(kept) => kept.title = title,
        Event::ManagerNoteEdited(kept) => kept.title = title,
        other => panic!("not a note being added or edited: {other:?}"),
    }
}

#[given(expr = "the last thing kept has the tournament {string}")]
fn the_last_thing_kept_has_the_tournament(world: &mut Notes, tournament: String) {
    match last_kept(world) {
        Event::ManagerNoteAdded(kept) => kept.tournament_id = tournament,
        other => panic!("not a note being added: {other:?}"),
    }
}

#[given("the manager note is rebuilt from its stream")]
#[when("the manager note is rebuilt from its stream")]
fn the_manager_note_is_rebuilt_from_its_stream(world: &mut Notes) {
    let made = world.rebuilt();
    world.keep(made);
}

// What it is asked ------------------------------------------------------------

#[when(expr = "the manager note {string} is added")]
fn the_manager_note_is_added(world: &mut Notes, title: String) {
    let made = world.added(&title);
    world.keep(made);
}

// Asking a note something may be refused, and the scenario says whether it expects that,
// so a refusal is kept rather than raised.
fn ask(
    world: &mut Notes,
    asking: impl FnOnce(&mut ManagerNote, &AccountId, ReadOnlyDate) -> Result<(), String>,
) {
    let (by, at) = (world.by(), world.at());
    let note = world.note.as_mut().expect("there is no note");
    if let Err(code) = asking(note, &by, at) {
        world.refusal = Some(code);
    }
}

#[when(expr = "the manager note is edited to {string}")]
fn the_manager_note_is_edited_to(world: &mut Notes, title: String) {
    let said = world.description.take().unwrap_or_default();
    ask(world, |note, by, at| {
        let (title, description) = title_and_description(&title, &said)?;
        note.edit(&title, description.as_ref(), by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

#[when("the manager note is deleted")]
fn the_manager_note_is_deleted(world: &mut Notes) {
    ask(world, |note, by, at| {
        note.delete(by, at)
            .map_err(|refusal| refusal.code().to_owned())
    });
}

// What it recorded, and what it is ---------------------------------------------

#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Notes, count: usize) {
    assert_eq!(world.note().recorded().len(), count);
}

#[then("the first thing it recorded is a manager's note being added")]
fn the_first_thing_it_recorded_is_being_added(world: &mut Notes) {
    assert!(
        matches!(
            world.note().recorded().first(),
            Some(Event::ManagerNoteAdded(_))
        ),
        "{:?}",
        world.note().recorded()
    );
}

#[then("the first thing it recorded is a manager's note being edited")]
fn the_first_thing_it_recorded_is_being_edited(world: &mut Notes) {
    assert!(
        matches!(
            world.note().recorded().first(),
            Some(Event::ManagerNoteEdited(_))
        ),
        "{:?}",
        world.note().recorded()
    );
}

#[then("the first thing it recorded is a manager's note being deleted")]
fn the_first_thing_it_recorded_is_being_deleted(world: &mut Notes) {
    assert!(
        matches!(
            world.note().recorded().first(),
            Some(Event::ManagerNoteDeleted(_))
        ),
        "{:?}",
        world.note().recorded()
    );
}

#[then(expr = "the manager note is known by {string}")]
fn the_manager_note_is_known_by(world: &mut Notes, id: String) {
    assert_eq!(world.note().id().value(), id);
}

#[then(expr = "the manager note is of the tournament {string}")]
fn the_manager_note_is_of_the_tournament(world: &mut Notes, id: String) {
    assert_eq!(world.note().tournament().value(), id);
}

#[then(expr = "the manager note is found at {string}")]
fn the_manager_note_is_found_at(world: &mut Notes, slug: String) {
    assert_eq!(world.note().slug().as_str(), slug);
}

#[then(expr = "the manager note is called {string}")]
fn the_manager_note_is_called(world: &mut Notes, title: String) {
    assert_eq!(world.note().title().as_str(), title);
}

#[then(expr = "the manager note says {string}")]
fn the_manager_note_says(world: &mut Notes, description: String) {
    assert_eq!(
        world
            .note()
            .description()
            .map(ManagerNoteDescription::as_str),
        Some(description.as_str())
    );
}

#[then("the manager note says nothing more")]
fn the_manager_note_says_nothing_more(world: &mut Notes) {
    assert!(world.note().description().is_none());
}

#[then(expr = "the manager note was written at {string}")]
fn the_manager_note_was_written_at(world: &mut Notes, moment: String) {
    assert_eq!(world.note().written_at().to_iso_string(), moment);
}

#[then("the manager note has never been edited")]
fn the_manager_note_has_never_been_edited(world: &mut Notes) {
    assert!(world.note().last_edited_at().is_none());
}

#[then(expr = "the manager note was last edited at {string}")]
fn the_manager_note_was_last_edited_at(world: &mut Notes, moment: String) {
    assert_eq!(
        world
            .note()
            .last_edited_at()
            .map(ReadOnlyDate::to_iso_string),
        Some(moment)
    );
}

#[then(regex = r"^the manager note has (not )?been deleted$")]
fn the_manager_note_has_been_deleted(world: &mut Notes, not: String) {
    assert_eq!(world.note().deleted(), not.is_empty());
}

// A refusal is of a title or a description when one is made that could not be a note's,
// and of the note when it will not do what it is asked: the scenario says which in its
// words, and either way it is a code.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Notes, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. A feature with steps of
    // its own beside it, as the aggregate's id and value objects have, is run by that target, and
    // every other feature in this folder and beneath it is the aggregate's. These steps are not
    // another target's, so a feature named after them is run here and not left to nobody.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/manager-note"
    );
    futures::executor::block_on(Notes::cucumber().fail_on_skipped().filter_run_and_exit(
        features,
        |feature, _, _| {
            feature.path.as_ref().is_some_and(|path| {
                let stem = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or_default();
                let steps = path.with_file_name(format!("{stem}.steps.rs"));
                !steps.exists() || steps.file_name() == std::path::Path::new(file!()).file_name()
            })
        },
    ));
}
