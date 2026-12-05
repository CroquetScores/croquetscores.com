import { stat } from "node:fs/promises";
import type { Pool } from "pg";

import { migrate } from "../database/migrate.js";
import { createPool } from "../database/pool.js";
import { pgRestoreProgramFor } from "./pgRestore.js";
import { withoutAddress } from "./withoutAddress.js";

export interface RestoreOutcome {
  readonly exitCode: 0 | 1;
}

/** What the script is told, as its settings give it (Config.ts). */
export interface RestoreSettings {
  /**
   * `DATABASE_URL`: where the Postgres is, and who it is asked as. Its own
   * database is not the one made, and is not touched.
   */
  readonly databaseUrl: string | undefined;
  /**
   * `PG_DUMP_PATH`, which names where pg_restore is as well: it is beside
   * pg_dump (pgRestore.feature).
   */
  readonly pgDumpPath: string | undefined;
}

/** What the script is given of the world it runs in. */
export interface RestoreWorld {
  readonly settings: RestoreSettings;
  /**
   * Makes the website's tables in the empty database at `address`. Throws
   * where it could not.
   */
  readonly makeTables: (address: string) => Promise<void>;
  /**
   * Puts the data of `file` into the tables of the database at `address`.
   * Throws, with what went wrong as its message, where it could not
   * (pgRestore.feature).
   */
  readonly restore: (request: {
    readonly address: string;
    readonly file: string;
    readonly program: string | undefined;
  }) => Promise<void>;
  readonly say: (line: string) => void;
}

// What a database made here may be called. It is put in a statement as an
// identifier, quoted, so what is allowed is what needs no more than that; and
// a name with a hyphen, as the development database has, is one.
const A_NAME = /^[A-Za-z0-9_-]{1,63}$/;

const isAFile = async (path: string): Promise<boolean> => {
  try {
    return (await stat(path)).isFile();
  } catch {
    return false;
  }
};

// The last of a path, as either kind of computer writes one.
const nameOfFile = (path: string): string => path.split(/[\\/]/).pop() ?? path;

/** `address` with another database for its own. */
const withDatabase = (address: string, database: string): string => {
  const url = new URL(address);
  url.pathname = `/${encodeURIComponent(database)}`;
  return url.toString();
};

/**
 * Makes the website's tables at `address` as every database of its is made
 * them: by the migrations.
 */
export const makeTablesByMigrating = async (address: string): Promise<void> => {
  const pool = createPool(address);
  try {
    await migrate(pool);
  } finally {
    await pool.end().catch(() => undefined);
  }
};

// What went wrong, with what it was caused by where that is said apart: a
// migration that fails says only which it was, and Postgres's reason is its
// cause, without which nobody could put it right.
const whyOf = (failure: unknown): string => {
  if (!(failure instanceof Error)) return String(failure);
  return failure.cause === undefined
    ? failure.message
    : `${failure.message} ${whyOf(failure.cause)}`;
};

/**
 * The script's work, with the arguments as the command line gives them
 * (restoreCli.feature): makes a database of the name, makes the website's
 * tables in it, and puts the file's data into them. Never into a database
 * that was there, and where it fails the one it made is dropped.
 */
export const runRestore = async (
  args: readonly string[],
  world: RestoreWorld,
): Promise<RestoreOutcome> => {
  const { say } = world;
  const [name, file] = args;

  if (args.length !== 2 || name === undefined || file === undefined) {
    say("Usage: db:restore -- <database name> <dump file>");
    return { exitCode: 1 };
  }
  if (!A_NAME.test(name)) {
    say(
      "The name is not one it will make: letters, digits, hyphens and underscores, and no more than 63 of them.",
    );
    return { exitCode: 1 };
  }
  if (!(await isAFile(file))) {
    say(`The file is not there: ${file}`);
    return { exitCode: 1 };
  }
  const { databaseUrl } = world.settings;
  if (databaseUrl === undefined || databaseUrl === "") {
    say("The database server is not named: DATABASE_URL.");
    return { exitCode: 1 };
  }

  let server: Pool | undefined;
  let created = false;
  try {
    // The server's own database, which is there whatever else is, since the
    // one being made cannot be asked of from itself.
    server = createPool(withDatabase(databaseUrl, "postgres"));
    const there = await server.query(
      "select 1 from pg_database where datname = $1",
      [name],
    );
    if (there.rowCount !== 0) {
      say(
        `A database called ${name} is already there. It is not restored into: a restore only makes a database.`,
      );
      return { exitCode: 1 };
    }

    await server.query(`create database "${name}"`);
    created = true;
    say(`Database '${name}' was created`);
    const address = withDatabase(databaseUrl, name);

    // The tables are the migrations' and not the file's: the first migration
    // refuses a database that already has the world ranking players' tables,
    // so one given them by the file could never be migrated. Restoring only
    // the events and the keys from the file first was tried and rejected:
    // pg_restore, asked for a table by name, leaves out its keys and indexes.
    await world.makeTables(address);
    say("The website's tables were made");

    // Said before it begins, since the import is the part that takes a while,
    // and a script that is silent that long cannot be told from one that has
    // stopped. By the file's own name, and not the whole of where it is.
    say(`Importing '${nameOfFile(file)}'...`);
    await world.restore({
      address,
      file,
      program: pgRestoreProgramFor(world.settings.pgDumpPath),
    });
    say(`The database ${name} was made, and the file was restored into it.`);
    say(
      `The read models are still to be made: with DATABASE_URL naming ${name}, run npm run db:rebuild-read-models.`,
    );
    return { exitCode: 0 };
  } catch (failure) {
    say("The restore failed.");
    say(`Why: ${withoutAddress(whyOf(failure), databaseUrl)}`);
    if (created && server !== undefined) {
      try {
        // Only the one it made, which it knows it did since it found none of
        // the name before it began.
        await server.query(`drop database if exists "${name}" with (force)`);
        say(`The database ${name} it made was dropped.`);
      } catch (dropping) {
        say(
          `The database ${name} it made could not be dropped: ${withoutAddress(dropping instanceof Error ? dropping.message : String(dropping), databaseUrl)}`,
        );
      }
    }
    return { exitCode: 1 };
  } finally {
    await server?.end().catch(() => undefined);
  }
};
