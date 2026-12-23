//! The steps of `restore.feature`, in `cli/restore.steps.rs`: the names and the file.

use cucumber::given;
use sqlx::AssertSqlSafe;
use std::sync::atomic::Ordering;
use url::Url;

use super::{FOLDERS, Restore, Server};

/// Gives the script the name of a database of the scenario's own that is not there.
///
/// # Panics
///
/// Never in practice: the scenario's database is made with the world.
#[given(expr = "the name of a database that is not there")]
fn the_name_of_a_database_that_is_not_there(world: &mut Restore) {
    world.name = Some(world.a_name_of_its_own());
}

/// Gives the script the name of a database of the scenario's own that is not there, filled out to
/// `letters` letters.
///
/// # Panics
///
/// Where the scenario's own name is longer than `letters` already.
#[given(expr = "the name of a database that is not there, of {int} letters")]
fn the_name_of_a_database_of_so_many_letters(world: &mut Restore, letters: usize) {
    let name = format!("{:x<letters$}", world.a_name_of_its_own());
    assert_eq!(name.len(), letters, "The name is longer already.");
    world.made.push(name.clone());
    world.name = Some(name);
}

/// Gives the script the name of a database of the scenario's own that is not there, with a hyphen
/// in it.
///
/// # Panics
///
/// Never in practice: the scenario's database is made with the world.
#[given(expr = "the name of a database that is not there, with a hyphen in it")]
fn the_name_of_a_database_with_a_hyphen(world: &mut Restore) {
    let name = format!("{}-too", world.a_name_of_its_own());
    world.made.push(name.clone());
    world.name = Some(name);
}

/// Makes a database of the scenario's own, and gives the script its name.
///
/// # Panics
///
/// Where the server cannot be reached, or does not make the database.
#[given(expr = "the name of a database that is there")]
async fn the_name_of_a_database_that_is_there(world: &mut Restore) {
    let name = world.a_name_of_its_own();
    // The name is vouched for to sqlx: it is the harness's own, with a word after it.
    sqlx::raw_sql(AssertSqlSafe(format!("create database \"{name}\"")))
        .execute(&world.database().pool())
        .await
        .expect("the database made");
    world.name = Some(name);
}

#[given(expr = "no database name is given")]
fn no_database_name_is_given(world: &mut Restore) {
    world.name = None;
}

/// What is between the quotation marks is taken as it is written, backslashes included. Never
/// added to the databases to drop: a name a scenario writes out is one the script refuses.
#[given(regex = r#"^the database name "(.*)"$"#)]
fn the_database_name(world: &mut Restore, name: String) {
    world.name = Some(name);
}

/// Writes a dump file in a folder of the scenario's own.
///
/// # Panics
///
/// Where the folder or the file cannot be written in the system's temporary folder.
#[given(expr = "a dump file")]
fn a_dump_file(world: &mut Restore) {
    let folder = std::env::temp_dir().join(format!(
        "zzz_delete_me_rust_restore_{}_{}",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&folder).expect("a folder for the file");
    let file = folder.join("2026-10-13-10-00-00.dump");
    std::fs::write(&file, "a dump").expect("the file written");
    world.folder = Some(folder);
    world.file = Some(file);
}

#[given(expr = "no dump file is given")]
fn no_dump_file_is_given(world: &mut Restore) {
    world.file_is_given = false;
}

/// Removes the dump file that was made.
///
/// # Panics
///
/// Where no dump file was made, or it cannot be removed.
#[given(expr = "the dump file is not there")]
fn the_dump_file_is_not_there(world: &mut Restore) {
    let file = world.file.as_ref().expect("No dump file was made.");
    std::fs::remove_file(file).expect("the file removed");
}

#[given(regex = r#"^the settings name pg_dump as "(.*)"$"#)]
fn the_settings_name_pg_dump_as(world: &mut Restore, program: String) {
    world.pg_dump = Some(program);
}

#[given(expr = "no server is named")]
fn no_server_is_named(world: &mut Restore) {
    world.server = Server::Unnamed;
}

#[given(expr = "the server is named {string}")]
fn the_server_is_named(world: &mut Restore, address: String) {
    world.server = Server::Named(address);
}

/// Port 1 of this computer, which nothing listens on, so that the connection is refused at once.
///
/// # Panics
///
/// Never in practice: the scenario's database is made with the world, and its address is one `Url`
/// reads and can be given another host and port.
#[given(expr = "the server is one that is not there")]
fn the_server_is_not_there(world: &mut Restore) {
    let mut url = Url::parse(&world.database().url()).expect("the scenario's address");
    url.set_host(Some("127.0.0.1")).expect("a host");
    url.set_port(Some(1)).expect("a port");
    world.server = Server::Named(url.into());
}

/// The scenario's own server, by the name of a database nobody made: the script asks the server
/// from the server's own database, whatever the address names.
///
/// # Panics
///
/// Never in practice: the scenario's database is made with the world, and its address is one `Url`
/// reads.
#[given(expr = "the server is named by a database that is not there")]
fn the_server_is_named_by_a_database_that_is_not_there(world: &mut Restore) {
    let nowhere = format!("{}_never_made", world.database().name());
    world.server = Server::Named(world.address_of(&nowhere));
}
