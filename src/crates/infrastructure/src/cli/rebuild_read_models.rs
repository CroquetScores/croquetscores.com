//! The script that makes the read models again, with database access off while it runs
//! (`cli/rebuild_read_models.feature`).
//!
//! It is given what it works with, the switch, the rebuild and the world it runs in, rather than
//! making them, so that a scenario can give it a rebuild that takes as long as it says and a clock
//! it moves.

use std::collections::VecDeque;
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::database::database_access::{
    DatabaseAccess, DatabaseAccessCode, DatabaseAccessRefused, MOST_MINUTES_OFF,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::cli::Exit;
use crate::cli::database_access::{flags_of, minutes_of, refusal_said};
use crate::read_models::rebuild::{RebuildProgress, Rebuilding, StreamsAndEvents};

/// What the script is given of the world it runs in.
#[async_trait]
pub trait ScriptWorld: Send + Sync {
    /// The moment it is now.
    fn now(&self) -> ReadOnlyDate;

    /// Waits for `duration`, so that a scenario need not.
    async fn wait(&self, duration: Duration);

    /// Says a line. Said as it happens, and not gathered up to say at the end, since a rebuild can
    /// take most of an hour and what it says is how an administrator knows it has not stuck.
    fn say(&self, line: &str);
}

const A_MINUTE: i64 = 60 * 1000;
// How many updates back the minutes left are worked out from. The streams come a kind at a time,
// and an event of one kind can take ten times as long as one of another, so an estimate from
// everything done so far is held down by the cheap accounts long after they are done. Ten updates
// is a thousand streams: enough that one slow hundred does not throw the estimate, and few enough
// that a kind that is done with is soon left out of it.
const UPDATES_TO_GO_BY: usize = 10;
// Minutes added to what is estimated to be left, when the site is told when it is expected back.
const IN_HAND: i64 = 5;
// How many times the events done are to be fewer than the events there are, for the estimate to be
// told to readers: a tenth. Of the events and not of the streams, since the first tenth of the
// streams may be the accounts alone, which are a sliver of the work.
const ENOUGH_TO_GO_BY: u64 = 10;
// How long the site is given to see that access is off: it reads the switch at most once in a
// second (file_database_access.feature).
const FOR_THE_SITE_TO_NOTICE: Duration = Duration::from_secs(1);
// Under a twentieth of a minute is not "0.0 minutes", which says nothing was done.
const UNDER_A_TENTH: i64 = A_MINUTE / 20;
// How to turn access on, said where the script could not. The switch's own command.
const TURN_IT_ON: &str = "npm run db:access -- on";

// What is said of how the script is used. It names its own command.
const USAGE: &str = "Usage: db:rebuild-read-models --minutes <minutes>";

// Digits in threes, with commas between, as a person reads them.
fn commas(digits: &str) -> String {
    let mut written = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            written.push(',');
        }
        written.push(digit);
    }
    written
}

fn count_said(count: u64) -> String {
    commas(&count.to_string())
}

fn counted_said(count: u64, what: &str) -> String {
    format!(
        "{} {what}{}",
        count_said(count),
        if count == 1 { "" } else { "s" }
    )
}

// `minutes`, which is never less than nothing, to `places` decimal places and with commas. A figure
// exactly halfway is rounded up, as JavaScript's `toFixed` and `toLocaleString` round it, which is
// what an administrator has always been told: Rust's own formatting rounds it to the even digit, so
// that 0.25 would be "0.2" and not "0.3".
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a figure of minutes is far from where a double loses a whole number, and is never less \
              than nothing"
)]
fn minutes_said(minutes: f64, places: u32) -> String {
    let scale = 10_u64.pow(places);
    let scaled = (minutes * scale as f64).round() as u64;
    let fraction = scaled % scale;
    format!(
        "{}.{fraction:0width$}",
        count_said(scaled / scale),
        width = places as usize
    )
}

// Minutes, to three decimal places and with commas, as the estimate is said.
#[expect(
    clippy::cast_precision_loss,
    reason = "a minute's milliseconds are held exactly by a double"
)]
fn minutes_left_said(milliseconds: f64) -> String {
    minutes_said(milliseconds / A_MINUTE as f64, 3)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "how long a rebuild took is far from where a double loses a whole number"
)]
fn took_said(milliseconds: i64) -> String {
    if milliseconds < UNDER_A_TENTH {
        "less than 0.1 minutes".to_owned()
    } else {
        format!(
            "{} minutes",
            minutes_said(milliseconds as f64 / A_MINUTE as f64, 1)
        )
    }
}

// How many whole minutes the page is told, which cannot be said in parts: rounded up, and no fewer
// than one, since a page that says "0 minutes" and goes on is worse than one that is a little long.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "a figure of minutes is far from where a double loses a whole number or a whole \
              number runs out"
)]
fn whole_minutes_left(milliseconds: f64) -> i64 {
    ((milliseconds / A_MINUTE as f64).ceil() as i64).max(1)
}

// What the script makes of how far the rebuild has got: an update each time the rebuild says a
// hundred streams are done, and the site's expected return moved with it.
struct Saying<'a> {
    world: &'a dyn ScriptWorld,
    access: &'a dyn DatabaseAccess,
    // Whether this script turned access off, and so has a return of its own to move.
    turned_off: bool,
    total: StreamsAndEvents,
    began: i64,
    // When each of the last updates was said and how many events were done then, the oldest first,
    // with when the read models began to be made again standing for the update before the first.
    gone_by: VecDeque<(i64, u64)>,
    said_it_could_not_move: bool,
}

#[async_trait]
impl RebuildProgress for Saying<'_> {
    async fn counted(&mut self, total: StreamsAndEvents) {
        self.total = total;
        self.world.say(&format!(
            "There {} {} in the event store.",
            if total.streams == 1 { "is" } else { "are" },
            counted_said(total.streams, "stream")
        ));
        self.world.say(&format!(
            "The event store holds {}.",
            counted_said(total.events, "event")
        ));
        self.began = self.world.now().to_millis();
        self.gone_by = VecDeque::from([(self.began, 0)]);
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of events and a span of milliseconds are far from where a double loses a \
                  whole number"
    )]
    async fn done(&mut self, completed: StreamsAndEvents) {
        // Not when everything is done: the next line says how long it took.
        if completed.streams >= self.total.streams {
            return;
        }
        let now = self.world.now();
        let at = now.to_millis();
        let (then, events_then) = self.gone_by.front().copied().unwrap_or((self.began, 0));
        // A stream holds at least one event, so the events done since are never none unless the
        // event store was changed under the rebuild; one is taken then rather than dividing by
        // nothing.
        let events_since = completed.events.saturating_sub(events_then).max(1);
        let events_left = self.total.events.saturating_sub(completed.events);
        let left = (at - then) as f64 / events_since as f64 * events_left as f64;
        self.gone_by.push_back((at, completed.events));
        if self.gone_by.len() > UPDATES_TO_GO_BY {
            self.gone_by.pop_front();
        }
        self.world.say(&format!(
            "{} of {} streams and {} of {} events completed, approximately {} minutes to complete.",
            count_said(completed.streams),
            count_said(self.total.streams),
            count_said(completed.events),
            count_said(self.total.events),
            minutes_left_said(left)
        ));
        self.move_return(completed, left, now).await;
    }
}

impl Saying<'_> {
    async fn move_return(&mut self, completed: StreamsAndEvents, left: f64, now: ReadOnlyDate) {
        // The return was set by somebody else, and is theirs to move.
        if !self.turned_off {
            return;
        }
        // The first events say little of the rest, so what a reader is told is left as it was
        // said until a tenth of them are done.
        if completed.events * ENOUGH_TO_GO_BY < self.total.events {
            return;
        }
        // What a reader is told follows what the rebuild has found out, with five minutes in hand,
        // and never more than can be said.
        let back = (whole_minutes_left(left) + IN_HAND).min(i64::from(MOST_MINUTES_OFF));
        #[expect(
            clippy::cast_precision_loss,
            reason = "no more than a day of minutes, which a double holds exactly"
        )]
        let Err(failure) = self.access.move_return(back as f64, now, None).await else {
            return;
        };
        // Somebody turned access on while this ran: there is no return to move, and it is theirs
        // to have turned on, so it is left on.
        if failure
            .downcast_ref::<DatabaseAccessRefused>()
            .is_some_and(|refused| refused.code() == DatabaseAccessCode::NotOff)
        {
            return;
        }
        // Any other is not worth the rebuild, which is most of an hour's work, for a figure on a
        // page. It is said once, so that it does not bury the updates.
        if !self.said_it_could_not_move {
            self.said_it_could_not_move = true;
            self.world.say(&format!(
                "The site's expected return could not be moved: {failure}"
            ));
        }
    }
}

// Turns access on and says so, or says it could not be and how to, rather than stopping with an
// error over the one fact that matters.
async fn turned_on(access: &dyn DatabaseAccess, world: &dyn ScriptWorld) -> bool {
    if let Err(failure) = access.turn_on().await {
        world.say(&format!(
            "Database access could not be turned on: {failure} Turn it on with: {TURN_IT_ON}"
        ));
        return false;
    }
    world.say("Database access is on.");
    true
}

/// The script's work, with the arguments as the command line gives them
/// (`cli/rebuild_read_models.feature`): turns database access off for the minutes the rebuild is
/// expected to take, makes the read models again with `rebuilding`, saying how far it has got,
/// says how long it took, and turns access on.
///
/// # Errors
///
/// Where access could not be turned off for any reason but that the switch refused, as a file that
/// could not be written: nothing has been rebuilt, and nothing needs turning on.
pub async fn run_rebuild_read_models(
    args: &[String],
    access: &dyn DatabaseAccess,
    rebuilding: &dyn Rebuilding,
    world: &dyn ScriptWorld,
) -> Result<Exit, Failure> {
    let refuse = |line: &str| {
        world.say(line);
        Ok(Exit::Failure)
    };
    if args.is_empty() {
        return refuse("The minutes are needed: --minutes <minutes>.");
    }
    // The minutes are the one flag, given once, with a value and nothing else: the flag with
    // nothing after it is told how the script is used. Words for readers are not taken, since a
    // rebuild that finds access off leaves what they were told as it was.
    let Some(value) = flags_of(args, "--minutes")
        .filter(|flags| flags.text.is_none())
        .and_then(|flags| flags.value)
    else {
        return refuse(USAGE);
    };
    let minutes = minutes_of(&value);

    // Turned off only where it is on, in one step with looking, so that two begun at once do not
    // both turn it off. Where it is already off, whoever turned it off has said when to come back
    // and what to tell readers, and often it is the person running this, who turned it off before
    // the data was loaded. A refusal would make them turn it on to run this and off again, and
    // turning it on at the end would end what they began. So it is left exactly as found: not
    // moved, and not turned on. Somebody else's maintenance is protected the same way, and so is
    // the rare case of two rebuilds at once, which now both go on.
    let turned_off = match access.turn_off_if_on(minutes, world.now(), None).await {
        Ok(()) => true,
        Err(failure) => {
            let Some(refused) = failure.downcast_ref::<DatabaseAccessRefused>() else {
                return Err(failure);
            };
            if refused.code() != DatabaseAccessCode::AlreadyOff {
                return refuse(&refusal_said(refused.code()));
            }
            false
        }
    };
    if turned_off {
        // Whole and from 1 to the most, or the switch would have refused it, so it is said as the
        // whole number it is.
        world.say(&format!("Database access is off for {minutes} minutes."));
        // Not waited for where it was already off: the site has seen that.
        world.wait(FOR_THE_SITE_TO_NOTICE).await;
    } else {
        world.say("Database access is already off, so it is not turned off again.");
    }

    let now = world.now().to_millis();
    let mut saying = Saying {
        world,
        access,
        turned_off,
        total: StreamsAndEvents::default(),
        began: now,
        gone_by: VecDeque::new(),
        said_it_could_not_move: false,
    };
    let rebuilt = rebuilding.rebuild(&mut saying).await;
    let began = saying.began;
    match rebuilt {
        Ok(events) => {
            world.say(&format!(
                "Every read model is made again from {} events.",
                count_said(events)
            ));
            world.say(&format!(
                "The rebuild took {}.",
                took_said(world.now().to_millis() - began)
            ));
        }
        Err(failure) => {
            // Every read model is as it was, being one transaction, so the site is safe to serve
            // and is not left down by a failure nobody is watching.
            world.say(&format!("The rebuild failed: {failure}"));
            if turned_off {
                turned_on(access, world).await;
            } else {
                world.say("Database access is left off, as it was.");
            }
            return Ok(Exit::Failure);
        }
    }

    if !turned_off {
        world.say("Database access is left off, as it was.");
        return Ok(Exit::Success);
    }
    // The rebuild is done and committed, so a failure to turn access on is the one thing the
    // administrator must be told, and how to put right.
    Ok(if turned_on(access, world).await {
        Exit::Success
    } else {
        Exit::Failure
    })
}
