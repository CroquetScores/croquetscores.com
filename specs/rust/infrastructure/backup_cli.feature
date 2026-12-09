Feature: Backing up the website's events, accounts' keys and world ranking players to a file

  The events are everything the website knows: every read model is made from
  them, and nothing else is kept that cannot be made again. The personal parts
  of an event are sealed with a key of the account's own, which is kept in a
  table of its own and not in the events (`account_keys.feature`), so a copy of
  the events is of no use without those keys.

  The players the world rankings know are not made from the events either.
  Their names can be read from the rankings again, but each is kept by an id
  the site gave it when it first met it, which the tournaments' players are
  kept with and which an app follows a player by. An id read again from the
  rankings would be a new one, and every app following the old would have
  lost its player. So the two tables of them, association croquet's
  `ac_world_ranking_players` and golf croquet's `gc_world_ranking_players`,
  are copied too.

  So the backup is of four tables, and of nothing else: not a read model, nor
  a session, nor an email waiting to be sent, which can all be made
  again or are not worth keeping.

  The backup is run on the administrator's own computer, from a task the
  operating system's scheduler starts, and not by the website. It is told the website's database, which it only reads
  (`WEBSITE_DATABASE_URL`), the folder the copies are kept in
  (`DATABASE_BACKUP_FOLDER`), and who is to hear how it went
  (`ADMINISTRATOR_EMAIL_ADDRESS`).

  Each run writes one file to the folder: those four tables as pg_dump makes
  them (`pg_dump.feature`), in the form pg_restore reads. pg_dump reads them
  all at one moment, so the keys in a copy are the keys of the events in it,
  and the world ranking players are the ones its events name.
  The file is named for the moment the run began, as
  2026-10-13-10-00-00.dump: the year, month, day, hour, minute and second,
  each of the last five with two digits. The moment is written in UTC, so
  that the names sort in the order the files were made whatever the
  computer's own time is doing, and the clocks going back an hour do not make
  one name twice.

  A file is written to a name of its own while pg_dump is making it and given
  its name only once pg_dump has finished, so that a folder never holds half
  a copy under the name of a whole one. A file is never replaced and never
  appended to, and a file already there is never removed: how many copies to
  keep is the administrator's to say, and a backup that removes its own
  earlier copies is one that a fault in it can leave with none.

  That has a cost, which is why it is said here. An account that is forgotten
  is forgotten by rewriting what is kept of it in the website's events, for
  good, and a file written before then still has it. The account stays readable in every file
  made before it was forgotten, for as long as the file is kept.

  The website is not turned off for it (`databaseAccess.feature`). pg_dump
  reads the tables as they were at one moment, so a copy is a true copy of
  them at that moment whether or not they were being written to as the copy
  was made.

  Whoever is named is told how every run went, by email, whether it worked or
  not: a backup that is only heard of when it fails is one nobody can tell
  has stopped running. A success says what the file is called, how big it is
  and how long it took. A failure says which step failed and why, so that it
  can be put right. Neither says the address or the password of the website's
  database.

  It exits with success where everything worked, and with failure where
  anything did not, so that the scheduler can show it, whatever the email did.

  The file, what it is called and what is said of it are the TypeScript
  site's script's, so that a folder may hold copies either made and either
  restores them.

  These scenarios run the script's own function, over a folder of the
  scenario's own, a pg_dump that the scenario can make write a file or fail,
  a mail sender the scenario can read and take down, and a clock the scenario
  sets.

  Background:
    Given a folder for the backups
    And the website's database is named
    And the administrator is "administrator@example.com"
    And the moment "2026-10-13T10:00:00Z"

  Rule: A dump of the events, the accounts' keys and the world ranking players is written to the folder

    Scenario: The dump is written to the folder
      When the backup is run
      Then the folder has 1 file

    Scenario: The file is named for the moment the run began
      When the backup is run
      Then the folder has the file "2026-10-13-10-00-00.dump"

    Scenario: A moment with single digits is written with two
      Given the moment "2026-01-02T03:04:05Z"
      When the backup is run
      Then the folder has the file "2026-01-02-03-04-05.dump"

    Scenario: The name is the moment the run began and not the moment it ended
      Given the dump takes 90 seconds
      When the backup is run
      Then the folder has the file "2026-10-13-10-00-00.dump"

    Scenario: The file holds what pg_dump made
      Given pg_dump makes "the tables as they were"
      When the backup is run
      Then the file "2026-10-13-10-00-00.dump" holds "the tables as they were"

    Scenario: The dump is of the website's database
      When the backup is run
      Then the dump was of the website's database

    Scenario: The events are dumped
      When the backup is run
      Then the dump was of the table "events"

    Scenario: The accounts' keys are dumped
      When the backup is run
      Then the dump was of the table "account_keys"

    Scenario: Association croquet's world ranking players are dumped
      When the backup is run
      Then the dump was of the table "ac_world_ranking_players"

    Scenario: Golf croquet's world ranking players are dumped
      When the backup is run
      Then the dump was of the table "gc_world_ranking_players"

    Scenario: Nothing else is dumped
      When the backup is run
      Then the dump was of 4 tables

    Scenario: The dump is written to a file of its own while it is made
      When the backup is run
      Then the dump was written to a name that is not the file's

    Scenario: The program is the one the settings name
      Given the settings name the program "C:\Program Files\PostgreSQL\18\bin\pg_dump.exe"
      When the backup is run
      Then the dump was made by "C:\Program Files\PostgreSQL\18\bin\pg_dump.exe"

    Scenario: The program is pg_dump where the settings name none
      When the backup is run
      Then the dump was made by "pg_dump"

    Scenario: Two runs at different moments make two files
      Given the backup is run
      And the moment "2026-10-14T10:00:00Z"
      When the backup is run
      Then the folder has 2 files

    Scenario: The first file is as it was after the second run
      Given pg_dump makes "the first"
      And the backup is run
      And pg_dump makes "the second"
      And the moment "2026-10-14T10:00:00Z"
      When the backup is run
      Then the file "2026-10-13-10-00-00.dump" holds "the first"

    Scenario: Files already there are left alone
      Given the folder has the file "2026-10-12-10-00-00.dump" holding "an earlier dump"
      When the backup is run
      Then the file "2026-10-12-10-00-00.dump" holds "an earlier dump"

    Scenario: Files already there are kept
      Given the folder has the file "2026-10-12-10-00-00.dump" holding "an earlier dump"
      When the backup is run
      Then the folder has 2 files

  Rule: A file is never replaced

    Scenario: A dump of a moment that has a file is not written over it
      Given the folder has the file "2026-10-13-10-00-00.dump" holding "an earlier dump"
      When the backup is run
      Then the file "2026-10-13-10-00-00.dump" holds "an earlier dump"

    Scenario: A dump of a moment that has a file is a failure
      Given the folder has the file "2026-10-13-10-00-00.dump" holding "an earlier dump"
      When the backup is run
      Then the backup exits with failure

    Scenario: A dump of a moment that has a file says so
      Given the folder has the file "2026-10-13-10-00-00.dump" holding "an earlier dump"
      When the backup is run
      Then the email says a file of that name was already there

    Scenario: A file of the dump's name made while pg_dump ran is not written over
      Given another run makes the file "2026-10-13-10-00-00.dump" holding "another run's" while pg_dump runs
      When the backup is run
      Then the file "2026-10-13-10-00-00.dump" holds "another run's"

    Scenario: A file of the dump's name made while pg_dump ran is a failure
      Given another run makes the file "2026-10-13-10-00-00.dump" holding "another run's" while pg_dump runs
      When the backup is run
      Then the backup exits with failure

    Scenario: A file of the dump's name made while pg_dump ran leaves no half of this one
      Given another run makes the file "2026-10-13-10-00-00.dump" holding "another run's" while pg_dump runs
      When the backup is run
      Then the folder has 1 file

  Rule: A dump that fails leaves no file

    Scenario: A dump that fails leaves the folder as it was
      Given pg_dump fails
      When the backup is run
      Then the folder has 0 files

    Scenario: A dump that fails part way leaves no half of one
      Given pg_dump fails part way
      When the backup is run
      Then the folder has 0 files

    Scenario: A dump that fails leaves the earlier files
      Given the folder has the file "2026-10-12-10-00-00.dump" holding "an earlier dump"
      And pg_dump fails
      When the backup is run
      Then the folder has 1 file

    Scenario: A dump that fails is a failure
      Given pg_dump fails
      When the backup is run
      Then the backup exits with failure

  Rule: The administrator is told how it went

    Scenario: A success is emailed to the administrator
      When the backup is run
      Then an email was sent to "administrator@example.com"

    Scenario: A success says it worked
      When the backup is run
      Then the email says the backup worked

    Scenario: A success says what the file is called
      When the backup is run
      Then the email says the file is called "2026-10-13-10-00-00.dump"

    Scenario: A success says how big the file is
      Given pg_dump makes "twenty-one bytes long"
      When the backup is run
      Then the email says the file is 21 bytes

    Scenario: A success says how long it took
      Given the dump takes 90 seconds
      When the backup is run
      Then the email says it took 1.5 minutes

    Scenario: A quick run says it took less than a tenth of a minute
      When the backup is run
      Then the email says it took less than 0.1 minutes

    Scenario: A whole number of minutes is said without a tenth
      Given the dump takes 120 seconds
      When the backup is run
      Then the email says it took 2 minutes

    Scenario: Half a tenth of a minute is said as the tenth above
      Given the dump takes 15 seconds
      When the backup is run
      Then the email says it took 0.3 minutes

    Scenario: A failure is emailed to the administrator
      Given pg_dump fails
      When the backup is run
      Then an email was sent to "administrator@example.com"

    Scenario: A failure says it failed
      Given pg_dump fails
      When the backup is run
      Then the email says the backup failed

    Scenario: A success's subject says the backup worked, with no warning
      When the backup is run
      Then the email subject is "Croquet Scores database backup worked"

    Scenario: A failure's subject begins with a warning and says the backup failed
      Given pg_dump fails
      When the backup is run
      Then the email subject is "WARNING: Croquet Scores database backup FAILED"

    Scenario: A failure says the dump could not be made
      Given pg_dump fails
      When the backup is run
      Then the email says the failure was making the dump

    Scenario: A failure says why
      Given pg_dump fails saying "the server closed the connection"
      When the backup is run
      Then the email says why: "the server closed the connection"

    Scenario: What pg_dump said is written as text and not as markup
      Given pg_dump fails saying "<b> & more"
      When the backup is run
      Then the email body has "Why: &lt;b&gt; &amp; more"

    Scenario: The website's address is not in the email of a success
      When the backup is run
      Then the email does not say the website's address

    Scenario: The website's address is not in the email of a failure
      Given pg_dump fails saying "could not connect to the server at the website's address"
      When the backup is run
      Then the email does not say the website's address

    Scenario: The website's password is not in the email of a failure
      Given pg_dump fails saying "could not connect to the server at the website's address"
      When the backup is run
      Then the email does not say the website's password

    Scenario: A success exits with success
      When the backup is run
      Then the backup exits with success

    Scenario: An email that cannot be sent is a failure
      Given email cannot be sent
      When the backup is run
      Then the backup exits with failure

    Scenario: An email that cannot be sent is said on the screen
      Given email cannot be sent
      When the backup is run
      Then the backup says the administrator could not be told

    Scenario: Why an email could not be sent is said without the website's password
      Given email cannot be sent, for a reason that names the website's address
      When the backup is run
      Then the backup does not say the website's password

    Scenario: An email that cannot be sent does not undo the copy
      Given email cannot be sent
      When the backup is run
      Then the folder has the file "2026-10-13-10-00-00.dump"

  Rule: It is told the database and the folder, before it does anything

    Scenario: Without the website's database it is refused
      Given the website's database is not named
      When the backup is run
      Then the backup exits with failure

    Scenario: Without the website's database it tells the administrator
      Given the website's database is not named
      When the backup is run
      Then the email says the failure was that the website's database is not named

    Scenario: Without the website's database nothing is written
      Given the website's database is not named
      When the backup is run
      Then the folder has 0 files

    Scenario: Without a folder it is refused
      Given no folder is named
      When the backup is run
      Then the backup exits with failure

    Scenario: Without a folder it tells the administrator
      Given no folder is named
      When the backup is run
      Then the email says the failure was that the folder is not named

    Scenario: A folder that is not there is refused
      Given the folder is not there
      When the backup is run
      Then the backup exits with failure

    Scenario: A folder that is not there tells the administrator
      Given the folder is not there
      When the backup is run
      Then the email says the failure was that the folder is not there

    Scenario: A folder that is not there is not made
      Given the folder is not there
      When the backup is run
      Then the folder is still not there

    Scenario: A folder that is not there does not ask pg_dump for anything
      Given the folder is not there
      When the backup is run
      Then pg_dump was not run

    Scenario: An argument is refused
      When the backup is run with "--all"
      Then the backup exits with failure

    Scenario: An argument is refused without running pg_dump
      When the backup is run with "--all"
      Then pg_dump was not run

  Rule: The website's database is reached through the tunnel

    The website's database listens on the server only, and this computer
    reaches it through an SSH tunnel on its own port 55432
    (`backup-and-restore.md`). The address is a setting in a file that is
    also used for development, where it is easily left pointing at a
    database on this computer. A backup of that would run every night, send
    a success each time, and be of nothing worth keeping, so any other
    address is refused before anything is dumped.

    Scenario: A database on this computer's own Postgres is refused
      Given the website's database is at "postgres://postgres:postgres@localhost:5432/croquet_scores_development"
      When the backup is run
      Then the backup exits with failure

    Scenario: A database on another computer is refused
      Given the website's database is at "postgres://backup:secret-word@website.example:5432/croquetscores"
      When the backup is run
      Then the backup exits with failure

    Scenario: A database that is refused tells the administrator
      Given the website's database is at "postgres://postgres:postgres@localhost:5432/croquet_scores_development"
      When the backup is run
      Then the email says the failure was that the website's database is not reached through the tunnel

    Scenario: A database that is refused is not dumped
      Given the website's database is at "postgres://postgres:postgres@localhost:5432/croquet_scores_development"
      When the backup is run
      Then pg_dump was not run

    Scenario: A database that is refused writes nothing
      Given the website's database is at "postgres://postgres:postgres@localhost:5432/croquet_scores_development"
      When the backup is run
      Then the folder has 0 files

    Scenario: The tunnel's port on another computer is refused
      Given the website's database is at "postgres://backup:secret-word@website.example:55432/croquetscores"
      When the backup is run
      Then the email says the failure was that the website's database is not reached through the tunnel

    Scenario: An address that is not an address is refused
      Given the website's database is at "not an address"
      When the backup is run
      Then the email says the failure was that the website's database is not reached through the tunnel

    Scenario: A port beside the tunnel's is refused
      Given the website's database is at "postgres://backup:secret-word@127.0.0.1:55433/croquetscores"
      When the backup is run
      Then the email says the failure was that the website's database is not reached through the tunnel

    Scenario: An address with no port is refused
      Given the website's database is at "postgres://backup:secret-word@127.0.0.1/croquetscores"
      When the backup is run
      Then the email says the failure was that the website's database is not reached through the tunnel

    Scenario: An address that names another host after the question mark is refused
      Given the website's database is at "postgres://backup:secret-word@127.0.0.1:55432/croquetscores?host=website.example"
      When the backup is run
      Then the email says the failure was that the website's database is not reached through the tunnel

    Scenario: An address that names another host after the question mark is not dumped
      Given the website's database is at "postgres://backup:secret-word@127.0.0.1:55432/croquetscores?host=website.example"
      When the backup is run
      Then pg_dump was not run

    Scenario: The tunnel's port by the number address is accepted
      Given the website's database is at "postgres://backup:secret-word@127.0.0.1:55432/croquetscores"
      When the backup is run
      Then the backup exits with success

    Scenario: The tunnel's port by the number address of the newer kind is accepted
      Given the website's database is at "postgres://backup:secret-word@[::1]:55432/croquetscores"
      When the backup is run
      Then the backup exits with success

    Scenario: The tunnel's port by the name localhost is accepted
      Given the website's database is at "postgres://backup:secret-word@localhost:55432/croquetscores"
      When the backup is run
      Then the backup exits with success

  Rule: Neither the address of the website's database nor a part of it is said

    pg_dump says where it could not reach, and in its own words: the whole
    address, or the host, or the user it was refused as. So each part is
    hidden wherever it is said, as it is written in the address and as it
    reads once the address's own spelling of a mark is undone.

    Scenario: The whole address is hidden as one thing
      Given pg_dump fails saying "could not reach the website's address at all"
      When the backup is run
      Then the email says why: "could not reach (a database) at all"

    Scenario: The host and its port are hidden
      Given pg_dump fails saying "connection to 127.0.0.1:55432 was refused"
      When the backup is run
      Then the email says why: "connection to (a database) was refused"

    Scenario: The host is hidden where it is said without its port
      Given pg_dump fails saying "connection to 127.0.0.1, port 1, was refused"
      When the backup is run
      Then the email says why: "connection to (a database), port 1, was refused"

    Scenario: The password is hidden where it is said alone
      Given pg_dump fails saying "the password secret-word was refused"
      When the backup is run
      Then the email says why: "the password (a database) was refused"

    Scenario: The user is hidden
      Given the website's database is at "postgres://nightly:secret-word@127.0.0.1:55432/croquetscores"
      And pg_dump fails saying "no role called nightly"
      When the backup is run
      Then the email says why: "no role called (a database)"

    Scenario: A part with another inside it is hidden whole
      Given the website's database is at "postgres://localhost-nightly:secret-word@localhost:55432/croquetscores"
      And pg_dump fails saying "the role localhost-nightly is not one"
      When the backup is run
      Then the email says why: "the role (a database) is not one"

    Scenario: A password with a mark the address spells out is hidden as it reads
      Given the website's database is at "postgres://backup:secret%40word@127.0.0.1:55432/croquetscores"
      And pg_dump fails saying "the password secret@word was refused"
      When the backup is run
      Then the email says why: "the password (a database) was refused"

    Scenario: A password with a mark the address spells out is hidden as it is written
      Given the website's database is at "postgres://backup:secret%40word@127.0.0.1:55432/croquetscores"
      And pg_dump fails saying "the password secret%40word was refused"
      When the backup is run
      Then the email says why: "the password (a database) was refused"

  Rule: What it says on the screen is what the email says

    Scenario: The file is said
      When the backup is run
      Then the backup says the file is called "2026-10-13-10-00-00.dump"

    Scenario: The size is said
      Given pg_dump makes "twenty-one bytes long"
      When the backup is run
      Then the backup says the file is 21 bytes

    Scenario: A failure is said
      Given pg_dump fails
      When the backup is run
      Then the backup says it failed

    Scenario: The website's password is not said of a failure
      Given pg_dump fails saying "could not connect to the server at the website's address"
      When the backup is run
      Then the backup does not say the website's password

    Scenario: An argument is answered with how it is run
      When the backup is run with "--all"
      Then the backup says how it is run
