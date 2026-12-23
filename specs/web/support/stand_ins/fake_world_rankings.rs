//! What stands in for the world rankings' site in a scenario: a server of the scenario's own that
//! serves each sport's list as the scenario says, and remembers what it was asked for. The site is
//! told where it is, as a deployment is told where the real lists are, and reads from it over the
//! wire.
//!
//! It answers with a few lines of HTTP of its own over a socket, rather than with a server
//! framework, so that holding an answer back and dropping the connection are what the scenario
//! says and nothing a framework decides.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cucumber::{given, then};
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

use super::super::asking::http::client;
use super::super::running::control::ask;
use super::super::running::site::site_told;
use super::super::world::WebWorld;

/// The two sports the rankings keep lists of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldRankingSport {
    /// Association croquet.
    Ac,
    /// Golf croquet.
    Gc,
}

impl WorldRankingSport {
    /// Where the real site keeps the sport's list, so that the paths are the real ones.
    pub fn path(self) -> &'static str {
        match self {
            Self::Ac => "/cgs/data_dir/names.dat",
            Self::Gc => "/gctest/data_source/players.txt",
        }
    }

    /// The sport as the test control names it.
    fn as_str(self) -> &'static str {
        match self {
            Self::Ac => "ac",
            Self::Gc => "gc",
        }
    }
}

/// How the fake answers a sport's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListAnswer {
    /// The list, as the scenario has written it.
    List,
    /// A failure, with nothing in its body.
    Failure,
    /// The list, once the reading has stopped waiting for it.
    Late,
    /// Nothing, until the fake is stopped.
    Held,
}

// A full name split as the real lists split it: the first word is the player's first name, and the
// rest their surname. Split where JavaScript's `indexOf` and `slice` would split it, so that a
// name of one word comes out.
fn first_and_surname(full_name: &str) -> (&str, &str) {
    if let Some(split) = full_name.split_once(' ') {
        split
    } else {
        let last = full_name.char_indices().last().map_or(0, |(at, _)| at);
        (&full_name[..last], full_name)
    }
}

// A line for a player the scenario names by their full name, laid out as the real lists lay
// theirs out.
fn line_naming(sport: WorldRankingSport, number: usize, full_name: &str) -> String {
    let (first, surname) = first_and_surname(full_name);
    match sport {
        WorldRankingSport::Ac => format!(
            "{number:>6},{surname},X,     ,England,   100,{first}{}",
            ", ".repeat(18)
        ),
        WorldRankingSport::Gc => {
            format!("{number},{surname},{first},{first},m,ENG,ENG,,2000,2000,,,,,1,0,0")
        }
    }
}

/// What the fake holds, shared with the tasks that answer for it.
#[derive(Debug)]
struct Held {
    asked: Vec<String>,
    ac_lines: Vec<Vec<u8>>,
    gc_lines: Vec<Vec<u8>>,
    ac_answer: ListAnswer,
    gc_answer: ListAnswer,
    numbered: usize,
    late_by: Duration,
    stopped: bool,
    // Every connection being answered, so that stopping drops them all, the late and the held
    // with the rest.
    answering: Vec<JoinHandle<()>>,
}

impl Held {
    fn lines(&mut self, sport: WorldRankingSport) -> &mut Vec<Vec<u8>> {
        match sport {
            WorldRankingSport::Ac => &mut self.ac_lines,
            WorldRankingSport::Gc => &mut self.gc_lines,
        }
    }

    fn answer(&self, sport: WorldRankingSport) -> ListAnswer {
        match sport {
            WorldRankingSport::Ac => self.ac_answer,
            WorldRankingSport::Gc => self.gc_answer,
        }
    }
}

/// The fake of the world rankings' site, listening on a port of its own.
#[derive(Debug)]
pub struct FakeWorldRankings {
    held: Arc<Mutex<Held>>,
    at: String,
    listening: Mutex<Option<JoinHandle<()>>>,
}

impl FakeWorldRankings {
    /// Starts a fake, with both lists empty and answered as they are.
    ///
    /// # Panics
    ///
    /// Where this machine gives no port to listen on.
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port for the fake of the world rankings");
        let at = format!("http://{}", listener.local_addr().expect("its address"));
        let held = Arc::new(Mutex::new(Held {
            asked: Vec::new(),
            ac_lines: Vec::new(),
            gc_lines: Vec::new(),
            ac_answer: ListAnswer::List,
            gc_answer: ListAnswer::List,
            numbered: 0,
            late_by: Duration::ZERO,
            stopped: false,
            answering: Vec::new(),
        }));
        let serving = Arc::clone(&held);
        let listening = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let answering = tokio::spawn(serve(Arc::clone(&serving), stream));
                serving.lock().expect("the fake").answering.push(answering);
            }
        });
        Self {
            held,
            at,
            listening: Mutex::new(Some(listening)),
        }
    }

    fn held(&self) -> std::sync::MutexGuard<'_, Held> {
        self.held.lock().expect("the fake")
    }

    /// The path of every request made of it, in order.
    pub fn asked(&self) -> Vec<String> {
        self.held().asked.clone()
    }

    /// Where the reading is told to find each sport's list: the association croquet list's, then
    /// the golf croquet list's.
    pub fn addresses(&self) -> (String, String) {
        (
            format!("{}{}", self.at, WorldRankingSport::Ac.path()),
            format!("{}{}", self.at, WorldRankingSport::Gc.path()),
        )
    }

    /// Adds a line naming `full_name` to `sport`'s list.
    pub fn names(&self, sport: WorldRankingSport, full_name: &str) {
        let numbered = {
            let mut held = self.held();
            held.numbered += 1;
            held.numbered
        };
        self.has(sport, line_naming(sport, numbered, full_name).into_bytes());
    }

    /// Adds a line naming `full_name` to `sport`'s list under the number `number`, as the
    /// rankings number a player they already list, whose name they have changed.
    pub fn names_as(&self, sport: WorldRankingSport, full_name: &str, number: usize) {
        self.has(sport, line_naming(sport, number, full_name).into_bytes());
    }

    /// Takes every line naming `full_name` off `sport`'s list.
    pub fn no_longer_names(&self, sport: WorldRankingSport, full_name: &str) {
        let (first, surname) = first_and_surname(full_name);
        self.held().lines(sport).retain(|line| {
            let line = String::from_utf8_lossy(line);
            let said: Vec<&str> = line.split(',').map(str::trim).collect();
            !said.contains(&first) || !said.contains(&surname)
        });
    }

    /// Adds `line` to `sport`'s list exactly as it is written.
    pub fn has(&self, sport: WorldRankingSport, line: Vec<u8>) {
        self.held().lines(sport).push(line);
    }

    /// Empties `sport`'s list.
    pub fn empties(&self, sport: WorldRankingSport) {
        self.held().lines(sport).clear();
    }

    /// Answers `sport`'s list as `how` says. A late answer comes `by` after it is asked for.
    pub fn answer(&self, sport: WorldRankingSport, how: ListAnswer, by: Duration) {
        let mut held = self.held();
        match sport {
            WorldRankingSport::Ac => held.ac_answer = how,
            WorldRankingSport::Gc => held.gc_answer = how,
        }
        held.late_by = by;
    }

    /// Stops answering, and drops every connection, so nothing reaches it.
    pub fn stop(&self) {
        let answering = {
            let mut held = self.held();
            if held.stopped {
                return;
            }
            held.stopped = true;
            std::mem::take(&mut held.answering)
        };
        if let Some(listening) = self.listening.lock().expect("the fake").take() {
            listening.abort();
        }
        for each in answering {
            each.abort();
        }
    }
}

impl Drop for FakeWorldRankings {
    fn drop(&mut self) {
        self.stop();
    }
}

// The path a request asks for, read from its first line. A request that says nothing readable is
// asked for as nothing, as Node reads one with no address.
async fn path_asked(stream: &mut TcpStream) -> String {
    let mut read = Vec::new();
    let mut buffer = [0_u8; 1024];
    while !read.windows(4).any(|end| end == b"\r\n\r\n") {
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(count) => read.extend_from_slice(&buffer[..count]),
        }
    }
    String::from_utf8_lossy(&read)
        .lines()
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .unwrap_or_default()
        .to_owned()
}

async fn serve(held: Arc<Mutex<Held>>, mut stream: TcpStream) {
    let path = path_asked(&mut stream).await;
    let (answer, late_by) = {
        let mut held = held.lock().expect("the fake");
        held.asked.push(path.clone());
        let sport = [WorldRankingSport::Ac, WorldRankingSport::Gc]
            .into_iter()
            .find(|each| each.path() == path);
        (sport.map(|sport| (sport, held.answer(sport))), held.late_by)
    };
    let Some((sport, how)) = answer else {
        written(&mut stream, 404, &[]).await;
        return;
    };
    match how {
        ListAnswer::Failure => written(&mut stream, 500, &[]).await,
        // Answered by nothing: stopping the fake drops the connection.
        ListAnswer::Held => std::future::pending().await,
        ListAnswer::Late => {
            tokio::time::sleep(late_by).await;
            list(&held, sport, &mut stream).await;
        }
        ListAnswer::List => list(&held, sport, &mut stream).await,
    }
}

// Each line ended the way the real lists end theirs, with nothing but a line feed, and nothing at
// all where there are no lines.
async fn list(held: &Mutex<Held>, sport: WorldRankingSport, stream: &mut TcpStream) {
    let body: Vec<u8> = held
        .lock()
        .expect("the fake")
        .lines(sport)
        .iter()
        .flat_map(|line| line.iter().copied().chain(std::iter::once(b'\n')))
        .collect();
    written(stream, 200, &body).await;
}

async fn written(stream: &mut TcpStream, status: u16, body: &[u8]) {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        _ => "Internal Server Error",
    };
    let content_type = if status == 200 {
        "content-type: text/plain\r\n"
    } else {
        ""
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\n{content_type}content-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    // Whatever the reader does with the answer is the reader's: one that has hung up is not the
    // fake's failure.
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body).await;
    let _ = stream.shutdown().await;
}

fn sport_called(name: &str) -> WorldRankingSport {
    match name {
        "association croquet" => WorldRankingSport::Ac,
        "golf croquet" => WorldRankingSport::Gc,
        _ => panic!("There is no world ranking list for {name}."),
    }
}

/// How long the site waits for a list, which the scenarios keep short.
const WAIT: Duration = Duration::from_millis(1000);

/// The scenario's fake, kept with the scenario.
struct Fake(Arc<FakeWorldRankings>);

/// The scenario's fake of the world rankings.
///
/// # Panics
///
/// Where the scenario has none.
pub fn fake_of(world: &WebWorld) -> Arc<FakeWorldRankings> {
    let Fake(fake) = world
        .kept::<Fake>()
        .expect("There is no fake of the world rankings.");
    Arc::clone(fake)
}

// The site is told where the lists are, as a deployment is, and how long to wait for them.
async fn pointed_at(world: &mut WebWorld, fake: &FakeWorldRankings, wait: Duration) {
    let (ac, gc) = fake.addresses();
    let wait = wait.as_millis().to_string();
    world.base_url = site_told(&[
        ("WORLD_RANKING_AC_ADDRESS", ac.as_str()),
        ("WORLD_RANKING_GC_ADDRESS", gc.as_str()),
        ("WORLD_RANKING_WAIT_MILLISECONDS", wait.as_str()),
    ])
    .await
    .base_url;
}

#[given("a fake of the world rankings")]
async fn a_fake_of_the_world_rankings(world: &mut WebWorld) {
    let fake = Arc::new(FakeWorldRankings::start().await);
    world.keep(Fake(Arc::clone(&fake)));
    pointed_at(world, &fake, WAIT).await;
}

/// Stops the scenario's fake, where it has one, when the scenario is over.
pub fn after(world: &WebWorld) {
    if let Some(Fake(fake)) = world.kept::<Fake>() {
        fake.stop();
    }
}

#[given(regex = r#"^the (association croquet|golf croquet) list names "([^"]*)"$"#)]
async fn the_list_names(world: &mut WebWorld, sport: String, full_name: String) {
    fake_of(world).names(sport_called(&sport), &full_name);
}

#[given(
    regex = r#"^the (association croquet|golf croquet) list names "([^"]*)" as the number (\d+)$"#
)]
async fn the_list_names_as_the_number(
    world: &mut WebWorld,
    sport: String,
    full_name: String,
    number: usize,
) {
    fake_of(world).names_as(sport_called(&sport), &full_name, number);
}

// Asked for as an app asks for the list from the start, with no key, which is what has the site
// refresh the names (`world_ranking_players.feature`). The refresh's own failure is no failure of
// the answer, so whether it read the list is what the scenario then sees of it.
#[given("the site has refreshed the association croquet names")]
async fn the_site_has_refreshed_the_association_croquet_names(world: &mut WebWorld) {
    let path = "/api/v1/ac/world-ranking-players";
    let answer = client()
        .get(format!("{}{path}", world.base_url))
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    assert_eq!(answer.status().as_u16(), 200, "{path} was refused.");
}

#[given(regex = r#"^the (association croquet|golf croquet) list no longer names "([^"]*)"$"#)]
async fn the_list_no_longer_names(world: &mut WebWorld, sport: String, full_name: String) {
    fake_of(world).no_longer_names(sport_called(&sport), &full_name);
}

#[given(regex = r#"^the (association croquet|golf croquet) list has the line "([^"]*)"$"#)]
async fn the_list_has_the_line(world: &mut WebWorld, sport: String, line: String) {
    fake_of(world).has(sport_called(&sport), line.into_bytes());
}

#[given(regex = r"^the (association croquet|golf croquet) list has an empty line$")]
async fn the_list_has_an_empty_line(world: &mut WebWorld, sport: String) {
    fake_of(world).has(sport_called(&sport), Vec::new());
}

// Nothing like either sport's lines, so that it is refused whichever list it is on.
#[given(regex = r"^the (association croquet|golf croquet) list has a line that cannot be read$")]
async fn the_list_has_a_line_that_cannot_be_read(world: &mut WebWorld, sport: String) {
    fake_of(world).has(sport_called(&sport), b"not a line of the list".to_vec());
}

// A whole golf croquet line, with its surname spelled in Latin-1, as a list saved in the wrong
// encoding would spell it: "Méndez", whose é is one byte that UTF-8 never begins a character
// with.
#[given(regex = r"^the (association croquet|golf croquet) list has a line that is not UTF-8$")]
async fn the_list_has_a_line_that_is_not_utf_8(world: &mut WebWorld, sport: String) {
    let latin_1: Vec<u8> = "1,Méndez,Ana,Ana,f,ESP,ESP,,1300,1300,,,,,0,0,0"
        .chars()
        .map(|each| u8::try_from(u32::from(each)).expect("a character of Latin-1"))
        .collect();
    fake_of(world).has(sport_called(&sport), latin_1);
}

#[given(regex = r"^the (association croquet|golf croquet) list is empty$")]
async fn the_list_is_empty(world: &mut WebWorld, sport: String) {
    fake_of(world).empties(sport_called(&sport));
}

#[given(
    regex = r"^the world rankings answer the (association croquet|golf croquet) list with a failure$"
)]
async fn the_world_rankings_answer_the_list_with_a_failure(world: &mut WebWorld, sport: String) {
    fake_of(world).answer(sport_called(&sport), ListAnswer::Failure, Duration::ZERO);
}

#[given(
    regex = r"^the world rankings answer the (association croquet|golf croquet) list with the list$"
)]
async fn the_world_rankings_answer_the_list_with_the_list(world: &mut WebWorld, sport: String) {
    fake_of(world).answer(sport_called(&sport), ListAnswer::List, Duration::ZERO);
}

#[given(
    regex = r"^the world rankings answer the (association croquet|golf croquet) list only after the reading has stopped waiting$"
)]
async fn the_world_rankings_answer_the_list_only_after_the_reading_has_stopped_waiting(
    world: &mut WebWorld,
    sport: String,
) {
    fake_of(world).answer(sport_called(&sport), ListAnswer::Late, WAIT * 2);
}

// Held back for as long as the scenario lasts, with the site told to wait longer than that, so
// that what is under way stays under way while the scenario looks at it. Stopping the fake lets
// go of it.
#[given(regex = r"^the world rankings hold back the (association croquet|golf croquet) list$")]
async fn the_world_rankings_hold_back_the_list(world: &mut WebWorld, sport: String) {
    let fake = fake_of(world);
    fake.answer(sport_called(&sport), ListAnswer::Held, Duration::ZERO);
    pointed_at(world, &fake, Duration::from_secs(60)).await;
}

// Nothing listening is as unreachable as a site gets.
#[given("the world rankings cannot be reached")]
async fn the_world_rankings_cannot_be_reached(world: &mut WebWorld) {
    fake_of(world).stop();
}

#[then(regex = r"^the (association croquet|golf croquet) list was not asked for$")]
async fn the_list_was_not_asked_for(world: &mut WebWorld, sport: String) {
    let asked = fake_of(world).asked();
    assert!(
        !asked.iter().any(|path| path == sport_called(&sport).path()),
        "Asked for {asked:?}."
    );
}

// Read from the fake rather than from the page, because what is asked is whether the site was
// asked anything at all.
#[then("nothing was asked of the world rankings")]
async fn nothing_was_asked_of_the_world_rankings(world: &mut WebWorld) {
    assert_eq!(fake_of(world).asked(), Vec::<String>::new());
}

// The players kept --------------------------------------------------------------------------

#[derive(Deserialize)]
struct Kept {
    names: Vec<String>,
}

// What the site holds, read from it as anybody would read them.
async fn kept(sport: WorldRankingSport) -> Vec<String> {
    ask(&format!("/world-ranking-players?sport={}", sport.as_str()))
        .await
        .json::<Kept>()
        .names
}

#[then(regex = r#"^"([^"]*)" is kept among the (association croquet|golf croquet) players$"#)]
async fn is_kept_among_the_players(_world: &mut WebWorld, full_name: String, sport: String) {
    let names = kept(sport_called(&sport)).await;
    assert!(names.contains(&full_name), "Kept {names:?}.");
}

#[then(regex = r#"^"([^"]*)" is not kept among the (association croquet|golf croquet) players$"#)]
async fn is_not_kept_among_the_players(_world: &mut WebWorld, full_name: String, sport: String) {
    let names = kept(sport_called(&sport)).await;
    assert!(!names.contains(&full_name), "Kept {names:?}.");
}

#[then(regex = r"^(\d+) (association croquet|golf croquet) players? (?:is|are) kept$")]
async fn players_are_kept(_world: &mut WebWorld, count: usize, sport: String) {
    let names = kept(sport_called(&sport)).await;
    assert_eq!(names.len(), count, "Kept {names:?}.");
}
