//! A stand-in for the world rankings' site, listening on a port of its own, which serves each
//! sport's list as a scenario says and remembers what it was asked for. A real HTTP server rather
//! than a stubbed client, so that what is read is what came over the wire. Stopping it leaves
//! nothing listening, which is as unreachable as a site gets.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::accounts::{ListAnswer, Rankings};

/// How long a late answer is held back by: longer than the reading waits for one.
pub const LATE_BY: Duration = Duration::from_secs(2);

/// Where the real site keeps each list, so that the paths are the real ones.
fn path_for(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "/cgs/data_dir/names.dat",
        WorldRankingSport::GolfCroquet => "/gctest/data_source/players.txt",
    }
}

/// A full name as its first name, then its surname, which is the rest.
fn split_name(full_name: &str) -> (&str, &str) {
    full_name.split_once(' ').unwrap_or((full_name, ""))
}

/// A line for a player the scenario names by their full name, laid out as the real lists lay theirs
/// out: the first word is the player's first name, and the rest their surname.
fn line_naming(sport: WorldRankingSport, number: u32, full_name: &str, country: &str) -> Vec<u8> {
    let (first, surname) = split_name(full_name);
    match sport {
        WorldRankingSport::AssociationCroquet => format!(
            "{number:>6},{surname},X,     ,England,   100,{first}{}",
            ", ".repeat(18)
        ),
        WorldRankingSport::GolfCroquet => {
            format!("{number},{surname},{first},{first},m,{country},{country},,2000,2000,,,,,1,0,0")
        }
    }
    .into_bytes()
}

#[derive(Debug, Default)]
struct Told {
    lines: HashMap<&'static str, Vec<Vec<u8>>>,
    answers: HashMap<&'static str, Answer>,
    numbered: u32,
    asked: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
struct Answer(ListAnswer);

#[derive(Debug)]
pub struct FakeWorldRankings {
    port: u16,
    told: Arc<Mutex<Told>>,
    listening: JoinHandle<()>,
}

fn answer(status: &str, body: &[u8]) -> Vec<u8> {
    let mut sent = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    sent.extend_from_slice(body);
    sent
}

impl FakeWorldRankings {
    /// The lists, served on a port of their own until they are dropped.
    ///
    /// # Panics
    ///
    /// Where no port on 127.0.0.1 can be listened on. A lock on what it was told, poisoned by a
    /// panic while it was held, panics the task answering a request, and not this.
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let port = listener.local_addr().expect("its address").port();
        let told: Arc<Mutex<Told>> = Arc::default();
        let answering = Arc::clone(&told);
        let listening = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let told = Arc::clone(&answering);
                tokio::spawn(async move {
                    let mut asked = Vec::new();
                    let mut buffer = [0_u8; 1024];
                    while !asked.ends_with(b"\r\n\r\n") {
                        match stream.read(&mut buffer).await {
                            Ok(0) | Err(_) => return,
                            Ok(read) => asked.extend_from_slice(&buffer[..read]),
                        }
                    }
                    let asked = String::from_utf8_lossy(&asked).into_owned();
                    let path = asked
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or_default()
                        .to_owned();
                    let served = {
                        let mut told = told.lock().expect("what it was told");
                        told.asked.push(path.clone());
                        WorldRankingSport::BOTH
                            .into_iter()
                            .find(|sport| path_for(*sport) == path)
                            .map(|sport| {
                                let how = told
                                    .answers
                                    .get(sport.code())
                                    .map_or(ListAnswer::List, |answer| answer.0);
                                // Each line ended the way the real lists end theirs, with nothing
                                // but a line feed, and nothing at all where there are no lines.
                                let list: Vec<u8> = told
                                    .lines
                                    .get(sport.code())
                                    .into_iter()
                                    .flatten()
                                    .flat_map(|line| {
                                        line.iter().copied().chain(std::iter::once(b'\n'))
                                    })
                                    .collect();
                                (how, list)
                            })
                    };
                    let Some((how, list)) = served else {
                        let _ = stream.write_all(&answer("404 Not Found", b"")).await;
                        return;
                    };
                    let answered = match how {
                        ListAnswer::List => answer("200 OK", &list),
                        ListAnswer::Late => {
                            tokio::time::sleep(LATE_BY).await;
                            answer("200 OK", &list)
                        }
                        ListAnswer::Failure => answer("500 Internal Server Error", b""),
                    };
                    let _ = stream.write_all(&answered).await;
                });
            }
        });
        Self {
            port,
            told,
            listening,
        }
    }

    /// Where the reading is told to find `sport`'s list.
    pub fn address_of(&self, sport: WorldRankingSport) -> String {
        format!("http://127.0.0.1:{}{}", self.port, path_for(sport))
    }

    /// What it has been told, held until the guard is dropped.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    fn told(&self) -> std::sync::MutexGuard<'_, Told> {
        self.told.lock().expect("what it was told")
    }
}

impl Rankings for FakeWorldRankings {
    /// Adds a line naming `full_name` to `sport`'s list, with the country a golf croquet line says,
    /// as the three letters that sport writes it in, which an association croquet line does not.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held; and, never
    /// in practice, where it has numbered more lines than a `u32` counts.
    fn names(&self, sport: WorldRankingSport, full_name: &str, country: Option<&str>) {
        let mut told = self.told();
        told.numbered += 1;
        let line = line_naming(sport, told.numbered, full_name, country.unwrap_or("ENG"));
        told.lines.entry(sport.code()).or_default().push(line);
    }

    /// Takes every line naming `full_name` off `sport`'s list.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    fn no_longer_names(&self, sport: WorldRankingSport, full_name: &str) {
        let (first, surname) = split_name(full_name);
        if let Some(lines) = self.told().lines.get_mut(sport.code()) {
            lines.retain(|line| {
                let text = String::from_utf8_lossy(line);
                let said: Vec<&str> = text.split(',').map(str::trim).collect();
                !said.contains(&first) || !said.contains(&surname)
            });
        }
    }

    /// Gives the player named `was` the name `now`, as the rankings do when a player's name is
    /// corrected: the line keeps its number, so it is still the same player.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    fn renames(&self, sport: WorldRankingSport, was: &str, now: &str) {
        let (old_first, old_surname) = split_name(was);
        let (first, surname) = split_name(now);
        let (first_at, surname_at) = match sport {
            WorldRankingSport::AssociationCroquet => (6, 1),
            WorldRankingSport::GolfCroquet => (3, 1),
        };
        if let Some(lines) = self.told().lines.get_mut(sport.code()) {
            for line in lines {
                let text = String::from_utf8_lossy(line).into_owned();
                let mut details: Vec<String> = text.split(',').map(str::to_owned).collect();
                if details.get(first_at).map(|detail| detail.trim()) == Some(old_first)
                    && details.get(surname_at).map(|detail| detail.trim()) == Some(old_surname)
                {
                    first.clone_into(&mut details[first_at]);
                    surname.clone_into(&mut details[surname_at]);
                    *line = details.join(",").into_bytes();
                }
            }
        }
    }

    /// Adds `line` to `sport`'s list exactly as it is written.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    fn has(&self, sport: WorldRankingSport, line: &[u8]) {
        self.told()
            .lines
            .entry(sport.code())
            .or_default()
            .push(line.to_vec());
    }

    /// Empties `sport`'s list.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    fn empties(&self, sport: WorldRankingSport) {
        self.told().lines.insert(sport.code(), Vec::new());
    }

    /// Answers `sport`'s list as `how` says.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    fn answers(&self, sport: WorldRankingSport, how: ListAnswer) {
        self.told().answers.insert(sport.code(), Answer(how));
    }

    fn cannot_be_reached(&self) {
        self.listening.abort();
    }

    /// The path of every request made of it, in order.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    fn asked(&self) -> Vec<String> {
        self.told().asked.clone()
    }

    fn path_of(&self, sport: WorldRankingSport) -> String {
        path_for(sport).to_owned()
    }
}

impl Drop for FakeWorldRankings {
    fn drop(&mut self) {
        self.listening.abort();
    }
}
