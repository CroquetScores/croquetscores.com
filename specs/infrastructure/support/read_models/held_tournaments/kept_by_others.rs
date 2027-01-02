//! What the steps of other files keep in the tournaments read models' world, in
//! `support/read_models/held_tournaments.rs`: the teams and players, the games, the parts, the
//! pages and the morning emails they made and were told.

use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::its_competitions::competition_games::GamesKept;
use croquetscores_application::operations::tournaments::its_competitions::competition_standings::StandingsKept;
use croquetscores_application::operations::tournaments::its_competitions::games_to_tell::WhoPlayed;
use croquetscores_application::operations::tournaments::itself::tournament_contents::{
    CompetitionOfApps, TournamentForAppsRead,
};
use croquetscores_application::operations::tournaments::itself::tournaments_of_account::{
    PartInTournamentOfAccount, TournamentOfAccount,
};
use croquetscores_application::operations::tournaments::public_pages::tournament_pages::{
    CompetitionInUse, CompetitionOfPage, PeopleOfTournament, PlayerOfPage, TournamentOfPage,
};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::{CompetitionPlayerId, GameId};
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_infrastructure::cli::Exit;
use croquetscores_infrastructure::cli::backup::EmailToSend;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use serde_json::Value;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use super::Lookup;

/// A person of a website, as they are kept.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct PersonKept {
    pub website: String,
    pub person: String,
    /// The name they are shown by.
    pub name: String,
    /// That name as a search looks in it.
    pub found_by: String,
}

/// How much was read of a table to answer something.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TableRead {
    pub table: String,
    /// How many times it was looked in, whether or not anything was there.
    pub times: i64,
    /// How many rows were taken from it.
    pub rows: i64,
}

/// A change to a tournament whose transaction is open until it is told to finish.
#[derive(Debug)]
#[allow(dead_code)]
pub struct Changing {
    pub tournament: String,
    /// Whether it came to wait for another before it was made.
    pub waited: bool,
    pub finish: oneshot::Sender<()>,
    pub change: JoinHandle<Result<(), String>>,
}

/// What the steps of the people of each website made and were told, in
/// `support/read_models/kept_people.rs`: the people as they were last read back, the changes that
/// are open, and what a search or a person's page last answered and read.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct KeptPeople {
    pub kept: Vec<PersonKept>,
    pub changing: Vec<Changing>,
    /// The names the last search found.
    pub found: Vec<String>,
    /// The tournaments of the page last asked for.
    pub page: Vec<String>,
    /// What was read of each table by whichever was asked last.
    pub read: Vec<TableRead>,
    /// The search over the one connection a page was asked for on many times.
    pub on_one_connection: Option<(Arc<UnitOfWork>, Arc<SearchByWebsite>)>,
}

/// A team the scenario added, with what it was last said to be, since an update says everything it
/// is again.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TeamMade {
    /// What the scenario goes on calling it, which is the name it was added with.
    pub name: String,
    /// What it is called now.
    pub called: String,
    pub tournament: String,
    pub id: TeamId,
    pub short_name: String,
}

/// A player the scenario added to a team, by the name they were added with.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TeamPlayerMade {
    pub name: String,
    pub team: String,
    pub tournament: String,
    pub team_id: TeamId,
    pub id: TeamPlayerId,
}

/// What the steps of what is in a tournament made and were told, in
/// `support/read_models/in_tournaments.rs`: its teams and their players, and what an app and the
/// players' pages last read.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct InTournaments {
    pub teams: Vec<TeamMade>,
    pub team_players: Vec<TeamPlayerMade>,
    /// What the last reading of a tournament for an app answered, where one was read.
    pub read: Lookup<TournamentForAppsRead>,
    /// What the last reading of a competition for an app answered.
    pub competition: Option<CompetitionOfApps>,
    /// What the players' pages were last told, or why they were told nothing.
    pub people: Option<Result<PeopleOfTournament, String>>,
    /// What the last reading back of a team's players found in the table, a row to each.
    pub team_players_held: Vec<Value>,
}

/// What the steps of a competition's games made and were told, in
/// `support/read_models/kept_games.rs`. Each thing is found by its name and where it is, written
/// "Sam Someone of Spring Open", "Sam Someone in Block A of Spring Open" and "the first in Block A
/// of Spring Open", so that two competitions can each have one.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct KeptGames {
    /// Whether the games of each competition are kept too, which only the feature about them
    /// stands up.
    pub keeping: bool,
    /// Each competition's own stream, by its id as it is written, with its events.
    pub streams: Vec<(String, Vec<Event>)>,
    pub players: Vec<(String, TournamentPlayerId)>,
    pub entries: Vec<(String, CompetitionPlayerId)>,
    pub games: Vec<(String, GameId)>,
    /// What the last reading back of a competition's games answered.
    pub kept: Option<GamesKept>,
    /// The ids of the competitions whose games are to be read back together, where a scenario names
    /// them.
    pub to_read_back: Vec<String>,
    /// What the last reading back of several competitions' games answered, by what the scenario
    /// calls each, or its id where the scenario calls it nothing.
    pub kept_of_each: Option<HashMap<String, GamesKept>>,
    /// How many questions the last reading back of several competitions' games asked of the
    /// database.
    pub questions_asked: Option<usize>,
    /// How many questions were counted before, to hold that to.
    pub questions_counted: Option<usize>,
    /// The games over the one connection they were read back on many times.
    pub on_one_connection: Option<(Arc<UnitOfWork>, Arc<CompetitionGames>)>,
    /// What the last reading back of a competition's standings answered.
    pub standings: Option<StandingsKept>,
    /// Who the games read back are said to be played by, where a scenario says so in place of the
    /// players the competition keeps.
    pub who: Option<HashMap<String, WhoPlayed>>,
}

/// What the steps of who has a part in each tournament made and were told, in
/// `support/read_models/parts_in_tournaments.rs`.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct OfAccounts {
    /// Whether who has a part in each tournament is kept too, which only the feature about it
    /// stands up.
    pub keeping: bool,
    /// The account for each address the scenario names, made the first time it is named.
    pub accounts: HashMap<String, AccountId>,
    /// What the last list of an account's tournaments answered.
    pub found: Vec<TournamentOfAccount>,
    /// What the last looking for the part of an account in one tournament answered.
    pub part: Lookup<PartInTournamentOfAccount>,
}

/// What the steps of what the pages show were told, in `support/read_models/of_pages.rs`.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct OfPages {
    /// What the last reading of a tournament's page answered, where one was read.
    pub page: Lookup<TournamentOfPage>,
    /// What the last reading of a tournament's competitions in use answered.
    pub in_use: Option<Vec<CompetitionInUse>>,
    /// What the last reading of a competition for its own page answered.
    pub competition: Lookup<CompetitionOfPage>,
    /// What the last reading of a competition's players for its page answered, or how it failed.
    pub players: Option<Result<Vec<PlayerOfPage>, String>>,
    /// What the last reading of the names of a tournament's players answered.
    pub names: Option<HashMap<String, String>>,
}

/// What the steps of the morning email of the tournaments added said of the world the script runs
/// in, and what the script did in it, in `cli/tournaments_added.steps.rs`.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct AddedEmailed {
    /// The moment the script runs at.
    pub now: Option<ReadOnlyDate>,
    pub administrator: String,
    pub unreadable: bool,
    pub email_fails: bool,
    pub emails: Vec<EmailToSend>,
    pub said: Vec<String>,
    pub exit: Option<Exit>,
}
