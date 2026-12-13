//! The script that backs up the website's events, accounts' keys and world ranking players to a
//! file (`backup_cli.feature`).
//!
//! What it writes, and what it calls it, is what the TypeScript site's script writes and calls it:
//! the four tables as `pg_dump` makes them, in a file named for the moment the run began. So a folder
//! of backups may hold files either made, and either restores them.

use std::path::Path;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use url::Url;

use crate::maintenance::Exit;
use crate::without_address::without_address;

/// The tables the backup is of, and no other: the events, the keys of the accounts that their
/// personal parts are sealed with, and the world ranking players of each sport, whose ids are the
/// site's own and could not be read from the rankings again.
pub const TABLES_BACKED_UP: [&str; 4] = [
    "events",
    "account_keys",
    "ac_world_ranking_players",
    "gc_world_ranking_players",
];

/// What the script is told, as its settings give it. Written out for debugging without the
/// database's address, since the address holds the database's password.
#[derive(Clone, PartialEq, Eq)]
pub struct BackupSettings {
    /// Who is told how it went.
    pub administrator: String,
    /// The website's database, which is only read.
    pub website_database: Option<String>,
    /// The folder the copies are kept in.
    pub folder: Option<String>,
    /// The program that dumps, where it is not `pg_dump` of the computer's own.
    pub program: Option<String>,
}

impl std::fmt::Debug for BackupSettings {
    // The database's address is left out: it holds the password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BackupSettings")
            .field("administrator", &self.administrator)
            .field("folder", &self.folder)
            .field("program", &self.program)
            .finish_non_exhaustive()
    }
}

/// What `pg_dump` is asked for. Written out for debugging without the address either, for the same
/// reason.
#[derive(Clone, PartialEq, Eq)]
pub struct DumpAsked {
    /// The address of the website's database.
    pub database: String,
    /// The file the dump is written to.
    pub file: String,
    /// The tables dumped.
    pub tables: Vec<String>,
    /// The `pg_dump` run, where it is not the one on the path.
    pub program: Option<String>,
}

impl std::fmt::Debug for DumpAsked {
    // The database's address is left out: it holds the password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DumpAsked")
            .field("file", &self.file)
            .field("tables", &self.tables)
            .field("program", &self.program)
            .finish_non_exhaustive()
    }
}

/// An email to the administrator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailToSend {
    /// Who it is sent to.
    pub to: String,
    /// What its subject says.
    pub subject: String,
    /// What it says.
    pub body: String,
}

/// What the script is given of the world it runs in.
#[async_trait]
pub trait BackupWorld: Send + Sync {
    /// Has the tables of the website's database dumped into the file, by the program
    /// (`pg_dump.feature`).
    ///
    /// # Errors
    ///
    /// With what went wrong as what it says, where it could not.
    async fn dump(&self, asked: &DumpAsked) -> Result<(), Failure>;

    /// Sends the email.
    ///
    /// # Errors
    ///
    /// Where it cannot.
    async fn send(&self, email: &EmailToSend) -> Result<(), Failure>;

    /// The moment it is now, which names the dump.
    fn now(&self) -> ReadOnlyDate;

    /// Says a line to whoever ran the script.
    fn say(&self, line: &str);
}

/// The port on this computer that the SSH tunnel to the website's database is opened on
/// (backup-and-restore.md).
const TUNNELS_PORT: u16 = 55432;

// The address is a setting in the file that development uses too, where it is easily left naming a
// database on this computer. That backup would succeed every night and be of nothing, so only the
// tunnel's port is dumped from. The port rather than the database's name, because the port is what
// the tunnel is and a name is only what somebody called it.
fn is_through_the_tunnel(address: &str) -> bool {
    let Ok(url) = Url::parse(address) else {
        return false;
    };
    // Anything after the path is refused, since pg_dump reads a "host" there in place of the one
    // before the colon, and the check would be of a host that is not the one dumped from.
    if url.query().is_some_and(|query| !query.is_empty())
        || url.fragment().is_some_and(|fragment| !fragment.is_empty())
    {
        return false;
    }
    url.port() == Some(TUNNELS_PORT)
        && matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"))
}

const A_MINUTE: i64 = 60 * 1000;

// Under a twentieth of a minute is not "0.0 minutes", which says nothing was done. Worked out in
// whole tenths, a half going up. The TypeScript site rounds the number as the computer holds it,
// so a few lengths that end in half a tenth, nine seconds for one, are said a tenth lower there.
fn took_said(milliseconds: i64) -> String {
    if milliseconds < A_MINUTE / 20 {
        return "less than 0.1 minutes".to_owned();
    }
    if milliseconds % A_MINUTE == 0 {
        return format!("{} minutes", milliseconds / A_MINUTE);
    }
    let tenths = (milliseconds * 10 + A_MINUTE / 2) / A_MINUTE;
    format!("{}.{} minutes", tenths / 10, tenths % 10)
}

/// What a dump made at `moment` is called, as 2026-10-13-10-00-00.dump. In UTC, so that the names
/// sort in the order the files were made whatever the computer's own time does.
#[must_use]
pub fn dump_name_of(moment: ReadOnlyDate) -> String {
    // A year of more than four digits is written with a sign, where the TypeScript site writes
    // none: no backup is made in one.
    // The moment as it is written everywhere, to the second, with a hyphen for each mark.
    let written = moment.to_iso_string();
    let to_the_second = written.split('.').next().unwrap_or(&written);
    format!("{}.dump", to_the_second.replace(['T', ':'], "-"))
}

// Text in an element needs only what would be read as markup escaped: a quotation mark or an
// apostrophe is not one there.
pub(crate) fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

struct Run<'a> {
    settings: &'a BackupSettings,
    world: &'a dyn BackupWorld,
}

impl Run<'_> {
    fn safe(&self, text: &str) -> String {
        without_address(text, self.settings.website_database.as_deref())
    }

    async fn tell_the_administrator(&self, worked: bool, paragraphs: &[String]) -> Exit {
        let email = EmailToSend {
            to: self.settings.administrator.clone(),
            // A failure says WARNING first, so that it stands out in an inbox among the successes,
            // which arrive every day and are only skimmed.
            subject: if worked {
                "Croquet Scores database backup worked"
            } else {
                "WARNING: Croquet Scores database backup FAILED"
            }
            .to_owned(),
            body: paragraphs
                .iter()
                .map(|each| format!("<p>{}</p>", escaped(each)))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        if let Err(failure) = self.world.send(&email).await {
            self.world.say(&format!(
                "The administrator could not be told: {}",
                self.safe(&failure.to_string())
            ));
            return Exit::Failure;
        }
        if worked { Exit::Success } else { Exit::Failure }
    }

    async fn failed(&self, step: &str, why: Option<&str>) -> Exit {
        let mut paragraphs = vec![
            "The backup failed.".to_owned(),
            format!("The failure was {step}."),
        ];
        if let Some(why) = why {
            paragraphs.push(format!("Why: {}", self.safe(why)));
        }
        for each in &paragraphs {
            self.world.say(each);
        }
        self.tell_the_administrator(false, &paragraphs).await;
        // A failure, whether or not the administrator could be told of it.
        Exit::Failure
    }
}

// Makes the dump under a name of its own and gives it its name once it is whole, and answers with
// how big it is.
async fn dump_to(world: &dyn BackupWorld, asked: &DumpAsked, file: &Path) -> Result<u64, Failure> {
    let partial = Path::new(&asked.file);
    remove_if_there(partial)?;
    world.dump(asked).await?;
    // Linked and then the partial name taken away, where a rename would quietly replace a dump of
    // the same name made in the same second. So the folder is on a disk that can give a file two
    // names, as the TypeScript site's has to be.
    std::fs::hard_link(partial, file)?;
    remove_if_there(partial)?;
    Ok(std::fs::metadata(file)?.len())
}

fn remove_if_there(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(failure) if failure.kind() != std::io::ErrorKind::NotFound => Err(failure),
        _ => Ok(()),
    }
}

/// The script's work, with the arguments as the command line gives them: has the events, the
/// accounts' keys and the world ranking players of the website's database dumped to a file of the
/// folder, named for the moment it began, and tells the administrator how it went.
pub async fn run_backup(
    args: &[String],
    settings: &BackupSettings,
    world: &dyn BackupWorld,
) -> Exit {
    let began = world.now();
    let run = Run { settings, world };

    if !args.is_empty() {
        world.say("Usage: db:backup");
        return Exit::Failure;
    }
    let Some(website_database) = settings
        .website_database
        .as_deref()
        .filter(|address| !address.is_empty())
    else {
        return run
            .failed("that the website's database is not named", None)
            .await;
    };
    if !is_through_the_tunnel(website_database) {
        return run
            .failed(
                "that the website's database is not reached through the tunnel",
                None,
            )
            .await;
    }
    let Some(folder) = settings
        .folder
        .as_deref()
        .filter(|folder| !folder.is_empty())
    else {
        return run.failed("that the folder is not named", None).await;
    };
    // Not made where it is not there: a backup written to a folder that was made for it under the
    // wrong drive's name, as a disk that was not plugged in, is a backup nobody will look for
    // there.
    if !Path::new(folder).is_dir() {
        return run.failed("that the folder is not there", None).await;
    }

    let name = dump_name_of(began);
    let file = Path::new(folder).join(&name);
    // A name of its own while it is made, so that the folder never holds half a copy under the
    // name of a whole one.
    let partial = Path::new(folder).join(format!("{name}.partial"));

    // Asked without following a link, so that a name that is taken is taken whatever it leads to.
    if file.symlink_metadata().is_ok() {
        return run
            .failed(
                &format!("making the dump, since a file of that name was already there: {name}"),
                None,
            )
            .await;
    }

    let asked = DumpAsked {
        database: website_database.to_owned(),
        file: partial.to_string_lossy().into_owned(),
        tables: TABLES_BACKED_UP.map(str::to_owned).to_vec(),
        program: settings.program.clone(),
    };
    let size = match dump_to(world, &asked, &file).await {
        Ok(size) => size,
        Err(failure) => {
            // The cleanup may fail too, and must not hide what failed or stop the administrator
            // being told.
            let _ = remove_if_there(&partial);
            return run
                .failed("making the dump", Some(&failure.to_string()))
                .await;
        }
    };

    let took = took_said(world.now().to_millis() - began.to_millis());
    // What was written is said wherever it is known, in the email and on the screen alike, so that
    // a task whose email did not come is read from its output.
    let paragraphs = [
        "The backup worked.".to_owned(),
        format!("The file is called {name}."),
        format!("The file is {size} bytes."),
        format!("It took {took}."),
    ];
    for each in &paragraphs {
        world.say(each);
    }
    run.tell_the_administrator(true, &paragraphs).await
}
