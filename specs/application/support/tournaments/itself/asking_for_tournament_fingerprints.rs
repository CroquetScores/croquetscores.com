//! The steps of asking for the fingerprints of a website's tournaments, over the world of the
//! application's features about accounts and tournaments: askings sent through the mediator the
//! application's tournaments are stood up in, with nobody signed in, what they answered, and what
//! was answered the time before, to compare a fingerprint with. Included by the steps of asking for
//! the fingerprints.
use croquetscores_application::operations::tournaments::itself::tournament_fingerprints::TournamentFingerprints;
use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentFingerprint;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the fingerprints of the tournaments of `website`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up or the asking panics in the mediator, as
    /// `Mediator::query` says.
    async fn ask_for_the_fingerprints(&mut self, website: &str) {
        let outcome = self
            .mediator()
            .query(TournamentFingerprints {
                website: website.to_owned(),
            })
            .await;
        self.tournaments.fingerprints_answered = self.answered_or_refused(outcome);
    }

    /// The fingerprints answered, once asking was not refused: a step reading them from a refused
    /// request would say there are none when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing was answered, the fingerprints not having been asked for or the asking having
    /// been refused.
    fn the_fingerprints_answered(&self) -> &[TournamentFingerprint] {
        self.tournaments
            .fingerprints_answered
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    /// The fingerprint among `fingerprints` of the tournament the scenario created as `name`, where
    /// there is one.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was created.
    fn fingerprint_of<'a>(
        &self,
        fingerprints: &'a [TournamentFingerprint],
        name: &str,
    ) -> Option<&'a str> {
        let id = self.tournament_named(name).value().to_owned();
        fingerprints
            .iter()
            .find(|each| each.id == id)
            .map(|each| each.fingerprint.as_str())
    }

    /// The fingerprint of `name` answered the time before, and the one answered now, each of which
    /// there has to be for the two to be compared.
    ///
    /// # Panics
    ///
    /// Where the fingerprints were not asked for before, `name` was not given one then or is not
    /// given one now, no tournament called `name` was created, or where nothing was answered, the
    /// fingerprints not having been asked for or the asking having been refused.
    fn before_and_now(&self, name: &str) -> (String, String) {
        let earlier = self
            .tournaments
            .fingerprints_before
            .as_deref()
            .expect("The fingerprints were not asked for before.");
        let before = self
            .fingerprint_of(earlier, name)
            .unwrap_or_else(|| panic!("{name} was not given a fingerprint before."));
        let now = self
            .fingerprint_of(self.the_fingerprints_answered(), name)
            .unwrap_or_else(|| panic!("{name} is not given a fingerprint now."));
        (before.to_owned(), now.to_owned())
    }
}

// Of croquetscores.com, and not of the website the request came to, since a scenario says that to
// make a tournament on another website and still asks about this one.
/// Asks for the fingerprints of the tournaments, and keeps them as those answered before.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_the_fingerprints` says, or it was
/// refused.
#[given(expr = "the fingerprints of the tournaments have been asked for")]
async fn have_been_asked_for(world: &mut Accounts) {
    world.ask_for_the_fingerprints("croquetscores.com").await;
    world.tournaments.fingerprints_before = world.tournaments.fingerprints_answered.take();
    assert!(
        world.tournaments.fingerprints_before.is_some(),
        "Asking was refused: {:?}",
        world.failure
    );
}

/// Asks for the fingerprints of the tournaments of croquetscores.com.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_the_fingerprints` says.
#[when(expr = "the fingerprints of the tournaments are asked for")]
async fn asked_for(world: &mut Accounts) {
    world.ask_for_the_fingerprints("croquetscores.com").await;
}

/// Asks for the fingerprints of the tournaments of `website`.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_the_fingerprints` says.
#[when(expr = "the fingerprints of the tournaments on {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String) {
    world.ask_for_the_fingerprints(&website).await;
}

/// Checks the tournament `name` is given a fingerprint.
///
/// # Panics
///
/// Where it is not, no tournament called `name` was created, or where nothing was answered, the
/// fingerprints not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is given a fingerprint")]
fn is_given(world: &mut Accounts, name: String) {
    assert!(
        world
            .fingerprint_of(world.the_fingerprints_answered(), &name)
            .is_some(),
        "The fingerprints answered are {:?}.",
        world.the_fingerprints_answered()
    );
}

/// Checks the tournament `name` is not given a fingerprint.
///
/// # Panics
///
/// Where it is, no tournament called `name` was created, or where nothing was answered, the
/// fingerprints not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is not given a fingerprint")]
fn is_not_given(world: &mut Accounts, name: String) {
    assert!(
        world
            .fingerprint_of(world.the_fingerprints_answered(), &name)
            .is_none(),
        "The fingerprints answered are {:?}.",
        world.the_fingerprints_answered()
    );
}

/// Checks how many fingerprints are answered.
///
/// # Panics
///
/// Where another number are answered, or where nothing was answered, the fingerprints not having
/// been asked for or the asking having been refused.
#[then(expr = "{int} fingerprints are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(
        world.the_fingerprints_answered().len(),
        count,
        "The fingerprints answered are {:?}.",
        world.the_fingerprints_answered()
    );
}

/// Checks the fingerprint of `name` is the one it was given before.
///
/// # Panics
///
/// Where it has changed, the fingerprints were not asked for before, `name` was not given one then
/// or is not given one now, no tournament called `name` was created, or where nothing was answered,
/// the fingerprints not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the fingerprint of {string} is as it was")]
fn is_as_it_was(world: &mut Accounts, name: String) {
    let (before, now) = world.before_and_now(&name);
    assert_eq!(now, before);
}

/// Checks the fingerprint of `name` is not the one it was given before.
///
/// # Panics
///
/// Where it is as it was, the fingerprints were not asked for before, `name` was not given one then
/// or is not given one now, no tournament called `name` was created, or where nothing was answered,
/// the fingerprints not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the fingerprint of {string} has changed")]
fn has_changed(world: &mut Accounts, name: String) {
    let (before, now) = world.before_and_now(&name);
    assert_ne!(now, before);
}
