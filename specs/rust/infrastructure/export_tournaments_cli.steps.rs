// The steps of export_tournaments_cli.feature: the export script, run as its own function over a
// folder of the scenario's own, which is a Git repository with a remote that is a repository on
// the same machine. Git is the computer's own, run for real, since what the script asks of it is
// what the scenarios are about; the screen is the scenario's, so that what was said is read. The
// tournaments are the application's over Postgres, stood up by
// infrastructure/support/postgres_accounts.rs behind the application's steps in
// application/support/, as the features of the public pages have them, since the script reads
// what those pages read. Not a harness of cargo's: cucumber reads the feature and calls them, and
// there are no tests besides (AI.md section 1).
#[path = "../application/support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../application/support/adding_blocks.rs"]
#[allow(dead_code)]
mod adding_blocks;
#[path = "../application/support/adding_competitions.rs"]
#[allow(dead_code)]
mod adding_competitions;
#[path = "../application/support/adding_knockouts.rs"]
#[allow(dead_code)]
mod adding_knockouts;
#[path = "../application/support/adding_players.rs"]
#[allow(dead_code)]
mod adding_players;
#[path = "../application/support/adding_swisses.rs"]
#[allow(dead_code)]
mod adding_swisses;
#[path = "../application/support/adding_team_players.rs"]
#[allow(dead_code)]
mod adding_team_players;
#[path = "../application/support/adding_teams.rs"]
#[allow(dead_code)]
mod adding_teams;
#[path = "../application/support/adding_tests.rs"]
#[allow(dead_code)]
mod adding_tests;
#[path = "../application/support/archiving_players.rs"]
#[allow(dead_code)]
mod archiving_players;
#[path = "../application/support/archiving_team_players.rs"]
#[allow(dead_code)]
mod archiving_team_players;
#[path = "../application/support/archiving_teams.rs"]
#[allow(dead_code)]
mod archiving_teams;
#[path = "../application/support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../application/support/asking_games.rs"]
#[allow(dead_code)]
mod asking_games;
#[path = "../application/support/commentaries.rs"]
#[allow(dead_code)]
mod commentaries;
#[path = "../application/support/confirming.rs"]
#[allow(dead_code)]
mod confirming;
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../application/support/entering_players.rs"]
#[allow(dead_code)]
mod entering_players;
#[path = "../application/support/identifying_api_keys.rs"]
#[allow(dead_code)]
mod identifying_api_keys;
#[path = "support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;
#[path = "../application/support/making_api_keys.rs"]
#[allow(dead_code)]
mod making_api_keys;
#[path = "../application/support/manager_notes.rs"]
#[allow(dead_code)]
mod manager_notes;
#[path = "support/old_site.rs"]
#[allow(dead_code)]
mod old_site;
#[path = "../application/support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
#[path = "support/postgres_accounts.rs"]
#[allow(dead_code)]
mod postgres_accounts;
#[path = "../application/support/reading_public_block.rs"]
#[allow(dead_code)]
mod reading_public_block;
#[path = "../application/support/reading_tournament_pages.rs"]
#[allow(dead_code)]
mod reading_tournament_pages;
#[path = "../application/support/registering.rs"]
#[allow(dead_code)]
mod registering;
#[path = "../application/support/resetting.rs"]
#[allow(dead_code)]
mod resetting;
#[path = "../application/support/sending_again.rs"]
#[allow(dead_code)]
mod sending_again;
#[path = "../application/support/signing_in.rs"]
#[allow(dead_code)]
mod signing_in;
#[path = "../application/support/signing_in_with_google.rs"]
#[allow(dead_code)]
mod signing_in_with_google;
#[path = "../application/support/team_player_requests.rs"]
#[allow(dead_code)]
mod team_player_requests;
#[path = "../application/support/team_requests.rs"]
#[allow(dead_code)]
mod team_requests;
#[path = "../application/support/tournaments.rs"]
#[allow(dead_code)]
mod tournaments;
#[path = "../application/support/updating_competitions.rs"]
#[allow(dead_code)]
mod updating_competitions;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use accounts::Accounts;
use async_trait::async_trait;
use croquetscores_application::mediator::Mediator;
use croquetscores_infrastructure::export_tournaments_cli::{
    ExportSettings, ExportWorld, GitEnded, run_export_tournaments,
};
use croquetscores_infrastructure::maintenance::Exit;
use cucumber::{World, given, then, when};

// The folders the scenarios of this run have made, counted so that no two have one name.
static FOLDERS: AtomicU32 = AtomicU32::new(0);

// Git run in `folder`, as the script's world runs it and as the scenario sets its folder up.
fn run_git(folder: &Path, args: &[&str], input: Option<&str>) -> std::io::Result<GitEnded> {
    let mut child = Command::new("git")
        .args(args)
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Written beside the reading of what Git says, since Git may say more than a pipe holds
    // before it has read what it was given, and each would wait on the other.
    let input = input.unwrap_or_default().to_owned();
    let writing = child.stdin.take().map(|mut stdin| {
        std::thread::spawn(move || {
            // Git may end before it has read what it was given, which is not a failure of ours:
            // its own exit says how it went.
            let _ = stdin.write_all(input.as_bytes());
        })
    });
    let ended = child.wait_with_output()?;
    if let Some(writing) = writing {
        let _ = writing.join();
    }
    Ok(GitEnded {
        code: ended.status.code().unwrap_or(1),
        said: String::from_utf8_lossy(&ended.stdout).into_owned(),
        complaint: String::from_utf8_lossy(&ended.stderr).into_owned(),
    })
}

// Git as the scenario sets it up, which has to work.
fn git(folder: &Path, args: &[&str]) -> String {
    let ended = run_git(folder, args, None).expect("Git could not be run.");
    assert_eq!(ended.code, 0, "git {args:?} failed: {}", ended.complaint);
    ended.said
}

// What the script's world keeps from one run to the next: the scenario's screen.
#[derive(Default)]
struct Script {
    said: Mutex<Vec<String>>,
}

// The world the script is given for a run: the computer's Git and files, the application the
// scenario stood up, and the scenario's screen.
struct Run<'a> {
    script: &'a Script,
    mediator: &'a Mediator,
}

#[async_trait]
impl ExportWorld for Run<'_> {
    async fn git(
        &self,
        folder: &Path,
        args: &[&str],
        input: Option<&str>,
    ) -> std::io::Result<GitEnded> {
        run_git(folder, args, input)
    }

    fn mediator(&self) -> &Mediator {
        self.mediator
    }

    fn say(&self, line: &str) {
        self.script
            .said
            .lock()
            .expect("what was said")
            .push(line.to_owned());
    }
}

// What a scenario keeps of the script and its run, behind the application's world.
struct Export {
    // The folder made for the scenario, which holds the folder for the export, called "export",
    // and its remote beside it.
    root: PathBuf,
    // Who would be told of a failure, kept for the rule that asks whether they were.
    administrator_email_address: String,
    script: Script,
    exit: Option<Exit>,
    // What the file last read says, once one has been read.
    read: Option<serde_json::Value>,
}

// The folder made for the scenario is its own and goes with it, whether it passed or not.
impl Drop for Export {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

impl Export {
    fn folder(&self) -> PathBuf {
        self.root.join("export")
    }

    fn remote(&self) -> PathBuf {
        self.root.join("remote.git")
    }

    fn said(&self) -> String {
        self.script.said.lock().expect("what was said").join("\n")
    }

    // Every file the folder holds, by its name from the folder, leaving out what Git keeps of its
    // own. Nothing where the folder is not there.
    fn files(&self) -> Vec<String> {
        fn held(folder: &Path, from: &Path, files: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(folder) else {
                return;
            };
            for entry in entries {
                let path = entry.expect("a file of the folder").path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|name| name != ".git") {
                        held(&path, from, files);
                    }
                } else {
                    let name = path.strip_prefix(from).expect("under the folder");
                    files.push(name.to_string_lossy().into_owned());
                }
            }
        }
        let mut files = Vec::new();
        held(&self.folder(), &self.folder(), &mut files);
        files.sort();
        files
    }
}

fn export(world: &Accounts) -> &Export {
    world.script.get::<Export>()
}

fn export_mut(world: &mut Accounts) -> &mut Export {
    world.script.get_mut::<Export>()
}

// The folder and what it is told ----------------------------------------------------------------

#[given(expr = "a folder for the export that is a Git repository, there and empty")]
fn a_folder_for_the_export(world: &mut Accounts) {
    let root = std::env::temp_dir().join(format!(
        "zzz_delete_me_rust_export_{}_{}",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ));
    // One of the name left by a run that was stopped would already have a remote.
    let _ = std::fs::remove_dir_all(&root);
    let made = Export {
        root,
        administrator_email_address: String::new(),
        script: Script::default(),
        exit: None,
        read: None,
    };
    std::fs::create_dir_all(made.remote()).expect("the remote's folder");
    std::fs::create_dir_all(made.folder()).expect("the folder");
    git(&made.remote(), &["init", "--bare", "-q", "-b", "main"]);
    let folder = made.folder();
    git(&folder, &["init", "-q", "-b", "main"]);
    // Its own, so that what the computer's settings say does not decide a scenario: who made a
    // commit, how lines end, and whether it is signed.
    git(&folder, &["config", "user.name", "Exporter"]);
    git(&folder, &["config", "user.email", "exporter@example.com"]);
    git(&folder, &["config", "core.autocrlf", "false"]);
    git(&folder, &["config", "commit.gpgsign", "false"]);
    world.script.put(made);
}

#[given(expr = "the folder has a remote of its own")]
fn the_folder_has_a_remote(world: &mut Accounts) {
    let made = export(world);
    let remote = made.remote();
    let remote = remote.to_str().expect("a path that can be written");
    git(&made.folder(), &["remote", "add", "origin", remote]);
}

#[given(expr = "the administrator is {string}")]
fn the_administrator_is(world: &mut Accounts, address: String) {
    export_mut(world).administrator_email_address = address;
}

#[given(expr = "the folder for the export is not there")]
fn the_folder_is_not_there(world: &mut Accounts) {
    std::fs::remove_dir_all(export(world).folder()).expect("the folder removed");
}

#[given(expr = "the folder for the export is not a Git repository")]
fn the_folder_is_not_a_repository(world: &mut Accounts) {
    std::fs::remove_dir_all(export(world).folder().join(".git"))
        .expect("its Git directory removed");
}

#[given(expr = "the folder has no remote")]
fn the_folder_has_no_remote(world: &mut Accounts) {
    git(&export(world).folder(), &["remote", "remove", "origin"]);
}

// The run ---------------------------------------------------------------------------------------

// Told what the command line would give it, each word an argument, from the folder made for the
// scenario, so that "export" names the folder for the export.
#[when(expr = "the export script is run with {string}")]
async fn the_script_is_run(world: &mut Accounts, arguments: String) {
    let args: Vec<String> = arguments.split_whitespace().map(str::to_owned).collect();
    let made = export(world);
    let settings = ExportSettings {
        working_folder: made.root.clone(),
    };
    let run = Run {
        script: &made.script,
        mediator: world.mediator(),
    };
    let exit = run_export_tournaments(&args, &settings, &run).await;
    export_mut(world).exit = Some(exit);
}

// How it ended and what it said -----------------------------------------------------------------

fn exit(world: &Accounts) -> Exit {
    export(world).exit.expect("The script has not been run.")
}

#[then(expr = "the export script exits with failure")]
fn exits_with_failure(world: &mut Accounts) {
    assert_eq!(exit(world), Exit::Failure, "{}", export(world).said());
}

#[then(expr = "the export script exits with success")]
fn exits_with_success(world: &mut Accounts) {
    assert_eq!(exit(world), Exit::Success, "{}", export(world).said());
}

fn says(world: &Accounts, words: &str) {
    let said = export(world).said();
    assert!(said.contains(words), "It said: {said}");
}

#[then(expr = "the export script says the folder is needed")]
fn says_the_folder_is_needed(world: &mut Accounts) {
    says(world, "The folder is needed");
}

#[then(expr = "the export script says the folder is not a Git repository")]
fn says_not_a_repository(world: &mut Accounts) {
    says(world, "the folder is not a Git repository");
}

#[then(expr = "the export script says the folder has no remote")]
fn says_no_remote(world: &mut Accounts) {
    says(world, "the folder has no remote");
}

// What the folder holds -------------------------------------------------------------------------

#[then(expr = "the folder has no files in it")]
fn the_folder_has_no_files(world: &mut Accounts) {
    assert_eq!(export(world).files(), Vec::<String>::new());
}

#[then(expr = "the folder has the file {string}")]
fn the_folder_has_the_file(world: &mut Accounts, name: String) {
    let files = export(world).files();
    assert!(files.contains(&name), "The folder has {files:?}.");
}

#[then(expr = "the folder does not have the file {string}")]
fn the_folder_does_not_have_the_file(world: &mut Accounts, name: String) {
    let files = export(world).files();
    assert!(!files.contains(&name), "The folder has {files:?}.");
}

#[then(expr = "the folder is still not there")]
fn the_folder_is_still_not_there(world: &mut Accounts) {
    assert!(!export(world).folder().exists());
}

#[then(expr = "the folder has no commits")]
fn the_folder_has_no_commits(world: &mut Accounts) {
    let commits = git(&export(world).folder(), &["rev-list", "--count", "--all"]);
    assert_eq!(commits.trim(), "0");
}

// What a file says -------------------------------------------------------------------------------

fn text_of(world: &Accounts, name: &str) -> String {
    std::fs::read_to_string(export(world).folder().join(name))
        .unwrap_or_else(|failure| panic!("{name} could not be read: {failure}"))
}

#[when(expr = "the file {string} is read")]
fn the_file_is_read(world: &mut Accounts, name: String) {
    let text = text_of(world, &name);
    let said = serde_json::from_str(&text).unwrap_or_else(|failure| panic!("{name}: {failure}"));
    export_mut(world).read = Some(said);
}

#[then(expr = "the file {string} is JSON")]
fn the_file_is_json(world: &mut Accounts, name: String) {
    let text = text_of(world, &name);
    serde_json::from_str::<serde_json::Value>(&text)
        .unwrap_or_else(|failure| panic!("{name}: {failure}"));
}

// The whole of the file, to the letter, since a folder is the same whichever site wrote it: the
// names in their order, two spaces a step in, and a new line at its end. The ids are the site's
// own and new each scenario, so the text given says "the id" where the tournament's goes and "the
// id of" a player, by their name, where theirs goes.
#[then(expr = "the file {string} is, with the id the site keeps {string} by:")]
async fn the_file_is(
    world: &mut Accounts,
    name: String,
    called: String,
    step: &cucumber::gherkin::Step,
) {
    let given = step.docstring.as_ref().expect("the text of the file");
    let id = world.tournament_named(&called);
    let tournament = world
        .tournaments_keeping()
        .tournament(&id)
        .await
        .unwrap_or_else(|| panic!("Nothing is kept of {called}."));
    // The longest name first, so that a player whose name starts another's does not take their
    // place; and every player before the tournament, since the words for a player's id end with
    // the words for the tournament's.
    let mut players = tournament.players();
    players.sort_by_key(|player| std::cmp::Reverse(player.name().as_str().len()));
    let mut expected = given.trim().to_owned();
    for player in players {
        let words = format!("the id of {}", player.name().as_str());
        expected = expected.replace(&words, &player.id().to_string());
    }
    let expected = format!("{}\n", expected.replace("the id", id.value()));
    assert_eq!(text_of(world, &name), expected);
}

// What the file last read says under `name`.
fn said_of(world: &Accounts, name: &str) -> serde_json::Value {
    let read = export(world).read.as_ref().expect("No file has been read.");
    read.get(name)
        .cloned()
        .unwrap_or_else(|| panic!("The file says nothing of {name}: {read}"))
}

#[then(expr = "the file says the tournament's name is {string}")]
fn says_the_name(world: &mut Accounts, name: String) {
    assert_eq!(said_of(world, "name"), name);
}

#[then(expr = "the file says the sport is {string}")]
fn says_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(said_of(world, "sport"), sport);
}

#[then(expr = "the file says the first day is {string}")]
fn says_the_first_day(world: &mut Accounts, day: String) {
    assert_eq!(said_of(world, "firstDay"), day);
}

#[then(expr = "the file says the last day is {string}")]
fn says_the_last_day(world: &mut Accounts, day: String) {
    assert_eq!(said_of(world, "lastDay"), day);
}

#[then(expr = "the file says the country is {string}")]
fn says_the_country(world: &mut Accounts, country: String) {
    assert_eq!(said_of(world, "country"), country);
}

#[then(expr = "the file says the region is {string}")]
fn says_the_region(world: &mut Accounts, region: String) {
    assert_eq!(said_of(world, "region"), region);
}

#[then(expr = "the file says the layout is version {int}")]
fn says_the_layout(world: &mut Accounts, layout: u32) {
    assert_eq!(said_of(world, "layout"), layout);
}

#[then(expr = "the file says the tournament's id is the one the site keeps {string} by")]
fn says_the_id(world: &mut Accounts, name: String) {
    let id = world.tournament_named(&name);
    assert_eq!(said_of(world, "tournamentId"), id.value());
}

#[then(regex = r"^the file says the tournament is (not )?(national|international)$")]
fn says_whether(world: &mut Accounts, not: String, level: String) {
    assert_eq!(said_of(world, &level), not.is_empty());
}

// Who played ------------------------------------------------------------------------------------

// The text itself, since a list of nothing read as JSON is the same however it was written.
#[then(expr = "the file {string} writes its players as {string}")]
fn writes_its_players_as(world: &mut Accounts, name: String, written: String) {
    let text = text_of(world, &name);
    let line = text
        .lines()
        .find(|line| line.starts_with("  \"players\": "))
        .unwrap_or_else(|| panic!("{name} does not say who played: {text}"));
    assert_eq!(line, format!("  \"players\": {written}"));
}

// The player the file last read calls `name`, or nothing where it names none.
fn player_said(world: &Accounts, name: &str) -> Option<serde_json::Value> {
    said_of(world, "players")
        .as_array()
        .expect("The players are not a list.")
        .iter()
        .find(|player| player["name"] == name)
        .cloned()
}

// What the file last read says under `of` of the player it calls `name`.
fn said_of_player(world: &Accounts, name: &str, of: &str) -> serde_json::Value {
    let player = player_said(world, name)
        .unwrap_or_else(|| panic!("The file does not name the player {name}."));
    player
        .get(of)
        .cloned()
        .unwrap_or_else(|| panic!("The file says nothing of {of} for {name}: {player}"))
}

#[then(expr = "the file names the player {string}")]
fn names_the_player(world: &mut Accounts, name: String) {
    assert!(player_said(world, &name).is_some());
}

#[then(expr = "the file does not name the player {string}")]
fn does_not_name_the_player(world: &mut Accounts, name: String) {
    assert_eq!(player_said(world, &name), None);
}

#[then(
    expr = "the file says the id of the player {string} is the one the tournament keeps them by"
)]
async fn says_the_players_id(world: &mut Accounts, name: String) {
    let kept = world.tournament_player_called(&name).await;
    assert_eq!(said_of_player(world, &name, "playerId"), kept.to_string());
}

#[then(expr = "the file says {string} represents {string}")]
fn says_represents(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(said_of_player(world, &name, "representing"), representing);
}

#[then(expr = "the file says {string} represents nothing")]
fn says_represents_nothing(world: &mut Accounts, name: String) {
    assert!(said_of_player(world, &name, "representing").is_null());
}

#[then(expr = "the file says the world rankings know {string} as {string}")]
fn says_the_world_rankings_know(world: &mut Accounts, name: String, known_as: String) {
    assert_eq!(said_of_player(world, &name, "worldRankingName"), known_as);
}

#[then(expr = "the file says {string} has the handicap {string}")]
fn says_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(said_of_player(world, &name, "handicap"), handicap);
}

#[then(expr = "the file says {string} has no handicap")]
fn says_no_handicap(world: &mut Accounts, name: String) {
    assert!(said_of_player(world, &name, "handicap").is_null());
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Accounts::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| {
                    world
                        .behind
                        .0
                        .as_ref()?
                        .downcast_ref::<std::sync::Arc<postgres_accounts::PostgresAccounts>>()
                        .map(|postgres| postgres.database())
                }) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/export_tournaments_cli.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
