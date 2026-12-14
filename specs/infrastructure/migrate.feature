Feature: Migrating the database

  The schema arrives as numbered SQL files applied in filename order. Each is
  recorded as it is applied, in the same transaction that applies it, so that
  it is never applied a second time.

  What any one migration makes is specified by whatever uses it, the first,
  which keeps events, by the Postgres event store's scenarios, and not here.
  What is here is what is true of the runner whatever there is to run.

  The files are the TypeScript site's own, read from where it keeps them, and
  what has been applied is written down as that site writes it: in the table
  it made, by the name of the file. So either runner finds what the other
  applied, and neither applies it again.

  These scenarios run against Postgres, since what is applied and what is
  written down is the whole of what is worth knowing here.

  Rule: What has been applied is written down

    Scenario: What has been applied is written down
      Given a migrated database
      Then the table "schema_migrations" exists

    Scenario: A migration is written down by the name of its file
      Given a migrated database
      Then "0001-initial.sql" is recorded as applied

    Scenario: Migrating again applies nothing
      Given a migrated database
      When the migrations are applied
      Then no migration is applied

  Rule: What the TypeScript site applied is not applied again

    Scenario: A database the TypeScript site migrated has nothing to apply
      Given a database migrated as the TypeScript site migrates one
      When the migrations are applied
      Then no migration is applied

    Scenario: A migration added since the TypeScript site migrated is the only one applied
      Given a database with no tables
      And a folder of migrations
      And the migration "0001-first.sql" applied as the TypeScript site applies one
      And the migration "0002-second.sql" making the table "second"
      When the migrations are applied
      Then the only migration applied is "0002-second.sql"

  Rule: Migrations are applied in the order of their names

    Scenario: The first applied is the first by name
      Given a database with no tables
      And a folder of migrations
      And the migration "0002-second.sql" making the table "second"
      And the migration "0001-first.sql" making the table "first"
      When the migrations are applied
      Then the first migration applied is "0001-first.sql"

    Scenario: The second applied is the second by name
      Given a database with no tables
      And a folder of migrations
      And the migration "0002-second.sql" making the table "second"
      And the migration "0001-first.sql" making the table "first"
      When the migrations are applied
      Then the second migration applied is "0002-second.sql"

    Scenario: A file that is not SQL is not applied
      Given a database with no tables
      And a folder of migrations
      And the migration "0001-first.sql" making the table "first"
      And the file "notes.txt" beside the migrations
      When the migrations are applied
      Then the only migration applied is "0001-first.sql"

  Rule: A migration that fails leaves no trace of having been attempted

    Scenario: A migration that fails is refused by a code
      Given a database with no tables
      And a folder of migrations
      And the migration "0001-broken.sql" making the table "half" and then failing
      When the migrations are applied
      Then migrating is refused with "Migrate.MigrationFailed"

    Scenario: The refusal names the migration
      Given a database with no tables
      And a folder of migrations
      And the migration "0001-broken.sql" making the table "half" and then failing
      When the migrations are applied
      Then the migration that failed is "0001-broken.sql"

    Scenario: A migration that fails is not written down
      Given a database with no tables
      And a folder of migrations
      And the migration "0001-broken.sql" making the table "half" and then failing
      When the migrations are applied
      Then "0001-broken.sql" is not recorded as applied

    Scenario: What a migration made before it failed is not kept
      Given a database with no tables
      And a folder of migrations
      And the migration "0001-broken.sql" making the table "half" and then failing
      When the migrations are applied
      Then the table "half" does not exist

    Scenario: The migrations before the one that failed stay applied
      Given a database with no tables
      And a folder of migrations
      And the migration "0001-first.sql" making the table "first"
      And the migration "0002-broken.sql" making the table "half" and then failing
      When the migrations are applied
      Then "0001-first.sql" is recorded as applied

    Scenario: The migrations after the one that failed are not applied
      Given a database with no tables
      And a folder of migrations
      And the migration "0001-broken.sql" making the table "half" and then failing
      And the migration "0002-second.sql" making the table "second"
      When the migrations are applied
      Then the table "second" does not exist

  Rule: Migrations that cannot be read are not taken for none

    A folder that is not there read as a folder with nothing in it would say
    that the database is up to date, when nothing is known of it.

    Scenario: A folder of migrations that is not there is refused
      Given a database with no tables
      And a folder of migrations that is not there
      When the migrations are applied
      Then migrating is refused with "Migrate.NotRead"

  Rule: Two runs at once apply each migration once

    Scenario: Two runs at once do not fail
      Given a database with no tables
      When the migrations are applied by two runs at once
      Then neither run is refused

    Scenario: Two runs at once apply each migration once
      Given a database with no tables
      When the migrations are applied by two runs at once
      Then each migration was applied by one run
