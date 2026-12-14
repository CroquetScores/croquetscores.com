// The site the scenarios talk to, started as a process of its own over a
// database of its own, and known only by its address. Nothing of the site's
// code is loaded here: what is started is a command, and what it is told is
// settings, as a person deploying it would tell it. Which command, and which
// makes its database, are settings too (`commandTold`), so that a site built
// elsewhere, as CI's is, can be named.
//
// One site and one database serve every scenario of a worker, and each
// scenario begins by telling the site to forget what the last one left
// (`forget`), since starting a site takes longer than most scenarios do. The
// control that does it exists only for a site over a database named as these
// are, and answers only to the token this makes up for the run
// (rust/crates/web/src/test_control.rs).
import { strict as assert } from "node:assert";
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { randomBytes } from "node:crypto";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import pg from "pg";

import { startStandInGoogle, stopStandInGoogle } from "./googleStandIn.js";

// The root of the repository, where the site's command is run from.
const root = resolve(import.meta.dirname, "..", "..", "..");

// What every database made here begins with, so that whoever finds one left
// behind knows what it was for, and so that the site will accept the control
// over it. Written out here and not read from the site: a site that changed
// the rule should fail these scenarios, which is what they are for.
const prefix = "zzz_delete_me_spec_w";

export interface RunningSite {
  readonly baseUrl: string;
  readonly token: string;
}

let starting: Promise<RunningSite> | undefined;

// What the site has written to its log, a line at a time, which a scenario about
// what is logged reads from where its own scenario began (`markTheLog`).
const logged: string[] = [];
let unfinished = "";

const keepLogged = (text: Buffer): void => {
  const lines = (unfinished + text.toString("utf8")).split("\n");
  unfinished = lines.pop() ?? "";
  logged.push(...lines.filter((line) => line.trim() !== ""));
};

/**
 * Has the run's database refuse connections and ends the ones the site holds,
 * as a database is lost: it stops accepting them and the ones it has are
 * ended. Done to the real database, so that the site is held to what Postgres
 * says when it is down. Each worker has a database of its own, so it is nobody
 * else's loss.
 */
export const takeTheDatabaseAway = async (): Promise<void> => {
  await site();
  assert.ok(maintenance !== undefined && databaseName !== undefined);
  await maintenance.query(
    `alter database "${databaseName}" with allow_connections false`,
  );
  await maintenance.query(
    `select pg_terminate_backend(pid) from pg_stat_activity
      where datname = $1 and pid <> pg_backend_pid()`,
    [databaseName],
  );
  // The site learns that its connections are gone a moment later. Waiting means
  // the next request meets a pool with nothing in it, as it does after an
  // outage has gone on a while, and not one handed a connection already dead.
  await new Promise((resolve) => setTimeout(resolve, 300));
};

/** Has the run's database take connections again. */
export const giveTheDatabaseBack = async (): Promise<void> => {
  if (maintenance === undefined || databaseName === undefined) return;
  await maintenance.query(
    `alter database "${databaseName}" with allow_connections true`,
  );
};

/** Where in the log the next scenario begins. */
export const markTheLog = (): number => logged.length;

/** What the site has logged since `mark`. */
export const loggedSince = (mark: number): readonly string[] =>
  logged.slice(mark);
let child: ChildProcess | undefined;
let databaseName: string | undefined;
let templateName: string | undefined;
let maintenance: pg.Pool | undefined;
let folder: string | undefined;

// Where the databases are made: the one the settings name, which the specs
// borrow for the length of a run and never write to.
const serverUrl = (): URL => {
  if (existsSync(join(root, ".env"))) process.loadEnvFile(join(root, ".env"));
  const given = process.env["DATABASE_URL"];
  if (given === undefined || given.trim() === "") {
    throw new Error(
      "DATABASE_URL is not set, so there is no Postgres to make the site's database in. Run npm run db:up.",
    );
  }
  return new URL(given);
};

const urlOf = (name: string): string => {
  const url = serverUrl();
  url.pathname = `/${name}`;
  return url.toString();
};

const freePort = (): Promise<number> =>
  new Promise((done, fail) => {
    const probe = createServer();
    probe.once("error", fail);
    probe.listen(0, "127.0.0.1", () => {
      const address = probe.address();
      probe.close(() => {
        if (address === null || typeof address === "string") {
          fail(new Error("No port was free."));
        } else done(address.port);
      });
    });
  });

// A program and what it is given, as a command is spawned.
interface Command {
  readonly program: string;
  readonly arguments: readonly string[];
}

// One of the two commands the run is told by its settings, as whoever deploys
// the site is told which to run: `WEB_SPECS_SITE_COMMAND` starts the site, and
// `WEB_SPECS_MIGRATE_COMMAND` makes its database's tables. Each is a program
// and its arguments, separated by spaces, so a program whose path has a space
// in it cannot be named. A program named by a path is found from the root of
// the repository, where the site is run, and one named alone is found as a
// shell finds it. Told nothing, it is the program of that name that cargo last
// built in rust/, in its debug folder of the target CARGO_TARGET_DIR names
// where it names one, read from rust/ as cargo reads it. It is built before a
// run (npm run build:site) and not here, where every worker would start the
// same build at once.
// Read as it is wanted and not as this is loaded, so that what .env says is
// read first (`serverUrl`).
const commandTold = (setting: string, built: string): Command => {
  const [program, ...given] = (process.env[setting] ?? "")
    .trim()
    .split(/\s+/)
    .filter((word) => word !== "");
  if (program === undefined) {
    return {
      program: resolve(
        root,
        "rust",
        process.env["CARGO_TARGET_DIR"] ?? "target",
        "debug",
        process.platform === "win32" ? `${built}.exe` : built,
      ),
      arguments: [],
    };
  }
  return {
    program: /[\\/]/.test(program) ? resolve(root, program) : program,
    arguments: given,
  };
};

const siteCommand = (): Command =>
  commandTold("WEB_SPECS_SITE_COMMAND", "croquetscores-site");

const migrateCommand = (): Command =>
  commandTold("WEB_SPECS_MIGRATE_COMMAND", "croquetscores-migrate");

// A command run to the end, whose failure says what it printed.
const run = (name: string, command: Command, env: NodeJS.ProcessEnv): void => {
  const { status, stdout, stderr, error } = spawnSync(
    command.program,
    command.arguments,
    { cwd: root, env, encoding: "utf8" },
  );
  // A program that could not be run at all, as one named that was never built,
  // has printed nothing, and is said by what stopped it instead.
  if (error !== undefined) {
    throw new Error(`${name} could not be run: ${error.message}`);
  }
  if (status !== 0) {
    throw new Error(
      `${name} failed (${String(status)}):\n${stdout}\n${stderr}`,
    );
  }
};

const secret = (): string => randomBytes(32).toString("base64");

const start = async (): Promise<RunningSite> => {
  maintenance = new pg.Pool({
    connectionString: serverUrl().toString(),
    max: 2,
  });
  const suffix = `${String(process.pid)}_${randomBytes(4).toString("hex")}`;

  // The schema is made once and copied, which takes a fraction of the time
  // that making it again does.
  templateName = `${prefix}${suffix}_t`;
  await maintenance.query(`create database "${templateName}"`);
  run("The migration", migrateCommand(), {
    ...process.env,
    DATABASE_URL: urlOf(templateName),
  });

  databaseName = `${prefix}${suffix}`;
  await maintenance.query(
    `create database "${databaseName}" template "${templateName}"`,
  );

  folder = mkdtempSync(join(tmpdir(), "web-spec-site-"));
  const token = randomBytes(16).toString("hex");
  siteEnvironment = {
    ...process.env,
    DATABASE_URL: urlOf(databaseName),
    DATABASE_ACCESS_FILE: join(folder, ".database-access"),
    TEST_CONTROL_TOKEN: token,
    // Written out here and not read from the site: what an account brought
    // over from the old site was hashed with, in the site's hands.
    OLD_SITE_PASSWORD_SALT: "the old site's site-wide salt",
    // The browser reaches the site on 127.0.0.1, which is trusted to say
    // which website it addressed, as something in front of the site would.
    TRUSTED_PROXY: "127.0.0.1",
    // Said at information, which a site is not by default, because scenarios
    // read what the log says of each request and of a refusal.
    LOG_LEVEL: "info",
    // Every scenario on a worker asks its one site for pages from 127.0.0.1,
    // so the allowance a reader is given would run out within a minute of
    // scenarios, and the rest would be refused.
    PAGE_REQUESTS_A_MINUTE: "1000000000",
    ADMINISTRATOR_EMAIL_ADDRESS: "administrator@example.com",
    ADMINISTRATOR_EMAIL_FROM_NAME: "The administrator",
    SESSION_COOKIE_SECRET: secret(),
    TOKEN_SIGNING_KEY: secret(),
    ACCOUNT_ENCRYPTION_KEY: secret(),
    ACCOUNT_EMAIL_ADDRESS_HASH_KEY: secret(),
    // Nothing here is sent anywhere: a site with no mail server writes
    // what it would send to a file.
    SMTP_HOST: "",
    SMTP_PORT: "",
    SMTP_USER_NAME: "",
    SMTP_PASSWORD: "",
    GOOGLE_CLIENT_ID: "",
    GOOGLE_CLIENT_SECRET: "",
    // Where Google answers, which a scenario about Google makes use of by
    // giving the site credentials (googleStandIn.ts).
    TEST_GOOGLE_ADDRESS: await startStandInGoogle(),
    FACEBOOK_APP_ID: "",
    FACEBOOK_APP_SECRET: "",
  };
  const running = await spawnSite({});
  child = running.child;
  return { baseUrl: running.baseUrl, token };
};

// What every site of a run is given, kept so that a site started with settings of
// its own over the same database is given the same keys: what is kept in the
// database is sealed with them.
let siteEnvironment: NodeJS.ProcessEnv = {};

/**
 * Starts a site over the run's database, told `settings` besides what it is
 * always told. The port is found free and then let go of before the site
 * listens on it, so that another worker's site, finding ports at the same
 * moment, can be given the same one; the site that loses says so and stops, and
 * is started again on another.
 */
const spawnSite = async (
  settings: Readonly<Record<string, string>>,
): Promise<{ child: ChildProcess; baseUrl: string }> => {
  for (let attempt = 1; ; attempt++) {
    try {
      return await spawnSiteOnAFreePort(settings);
    } catch (failure) {
      const taken =
        failure instanceof Error && failure.message.includes("EADDRINUSE");
      if (!taken || attempt === 5) throw failure;
    }
  }
};

const spawnSiteOnAFreePort = async (
  settings: Readonly<Record<string, string>>,
): Promise<{ child: ChildProcess; baseUrl: string }> => {
  const token = siteEnvironment["TEST_CONTROL_TOKEN"];
  if (token === undefined) {
    throw new Error("A site was started before the run made its token.");
  }
  const port = await freePort();
  const command = siteCommand();
  const spawned = spawn(command.program, command.arguments, {
    cwd: root,
    stdio: ["ignore", "pipe", "pipe"],
    env: { ...siteEnvironment, ...settings, PORT: String(port) },
  });
  // What this site has said, kept apart from the run's log so that a site that
  // does not start can be asked what it was doing.
  const said: string[] = [];
  const keep = (text: Buffer): void => {
    keepLogged(text);
    said.push(
      ...text
        .toString()
        .split("\n")
        .filter((line) => line.trim() !== ""),
    );
  };
  spawned.stdout.on("data", keep);
  spawned.stderr.on("data", keep);
  // A program that could not be started at all, as one named that was never
  // built, says so by this and not by stopping, and would otherwise end the
  // worker as a failure nothing was listening for.
  let notStarted: Error | undefined;
  spawned.once("error", (failure) => {
    notStarted = failure;
  });
  // Said when the pipes are drained and not when the process exits: the exit
  // can be seen before the last of what it printed has been read, and the
  // retry for a port that was taken depends on reading EADDRINUSE there.
  const drained = new Promise<void>((done) => spawned.once("close", done));
  const baseUrl = `http://127.0.0.1:${String(port)}`;
  try {
    await ready(baseUrl, token, spawned, drained, said, () => notStarted);
  } catch (failure) {
    // Not handed to anything that would stop it later, so stopped here.
    spawned.kill();
    throw failure;
  }
  return { child: spawned, baseUrl };
};

// A site a scenario started with settings of its own, which is the one the
// scenario talks to until it ends.
let another:
  | {
      child: ChildProcess;
      running: RunningSite;
      settings: Readonly<Record<string, string>>;
    }
  | undefined;

/**
 * A site told `settings`, as a deployment is told its settings by the
 * environment, over the same database as the run's other site. It is the site the
 * scenario's control calls go to until the scenario ends (`endAnotherSite`).
 */
export const siteTold = async (
  settings: Readonly<Record<string, string>>,
): Promise<RunningSite> => {
  const { token } = await site();
  // What an earlier step of the scenario told its site is told still: the
  // scenario says one setting at a time, and has one site.
  const told = { ...another?.settings, ...settings };
  await endAnotherSite();
  const started = await spawnSite(told);
  another = {
    child: started.child,
    running: { baseUrl: started.baseUrl, token },
    settings: told,
  };
  return another.running;
};

/** Stops the site a scenario started for itself, if it did. */
export const endAnotherSite = async (): Promise<void> => {
  const ending = another;
  another = undefined;
  if (ending === undefined || ending.child.exitCode !== null) return;
  await new Promise<void>((done) => {
    ending.child.once("exit", () => done());
    ending.child.kill();
    setTimeout(done, 10_000);
  });
};

// Asked until it answers, since a site that is still starting refuses the
// connection. A site that stops instead is said so, rather than waited for.
const ready = async (
  baseUrl: string,
  token: string,
  launched: ChildProcess,
  drained: Promise<void>,
  said: readonly string[],
  notStarted: () => Error | undefined,
): Promise<void> => {
  // What the site last said, which is what there is to go on where it neither
  // answers nor stops.
  const lately = (): string =>
    said.length === 0
      ? "It has said nothing."
      : `It last said:\n${said.slice(-15).join("\n")}`;
  const until = Date.now() + 120_000;
  // What the control last answered, so that a site that is up and refusing is
  // not reported as one that was slow to start.
  let answered: string;
  for (;;) {
    const failure = notStarted();
    if (failure !== undefined) {
      throw new Error(`The site could not be started: ${failure.message}`);
    }
    if (launched.exitCode !== null) {
      await drained;
      throw new Error(
        `The site stopped with code ${String(launched.exitCode)}. ${lately()}`,
      );
    }
    // Answering is not enough: another worker's site may have taken the port
    // between its being found free and this site listening on it, and that
    // site answers too. Only ours knows the token, so only ours says yes to
    // the clock. The other is waited out until this site stops with
    // EADDRINUSE, and is started again on another port.
    try {
      const answer = await fetch(`${baseUrl}/__test/clock`, {
        headers: { "x-test-control": token },
        // A port that accepts and never answers is not waited on past the
        // deadline.
        signal: AbortSignal.timeout(5_000),
      });
      if (answer.status === 200) return;
      answered = `status ${String(answer.status)}`;
    } catch {
      // Refused, since a site that is still starting is not listening yet.
      answered = "nothing, as it was not listening or did not answer";
    }
    if (Date.now() > until) {
      throw new Error(
        `The site did not start. Its test control answered ${answered}. ${lately()}`,
      );
    }
    await new Promise((later) => setTimeout(later, 250));
  }
};

/** The site, started by the first scenario that asks and the same for the rest. */
export const site = (): Promise<RunningSite> => {
  if (another !== undefined) return Promise.resolve(another.running);
  starting ??= start();
  return starting;
};

// Whether a request failed because the site closed its connection before
// answering, which undici says with a socket error as the cause.
const closedBeforeAnswering = (failure: unknown): boolean =>
  failure instanceof TypeError &&
  failure.cause instanceof Error &&
  "code" in failure.cause &&
  failure.cause.code === "UND_ERR_SOCKET";

// Sent again where the site closed the connection before answering. Node's
// fetch sends a request on a connection it kept open from an earlier one, and a
// site that closes that connection as the request goes out leaves it with no
// answer, which says nothing of what the site would have answered. Only for a
// call that does the same however many times it is made, since the site may
// have done it before the connection closed.
const sentUntilAnswered = async (
  url: string,
  init: RequestInit,
): Promise<Response> => {
  for (let attempt = 1; ; attempt++) {
    try {
      return await fetch(url, init);
    } catch (failure) {
      if (attempt === 3 || !closedBeforeAnswering(failure)) throw failure;
    }
  }
};

/** Tells the site to forget what the last scenario left, and its clock too. */
export const forget = async (): Promise<void> => {
  const { baseUrl, token } = await site();
  // Access off is outside the database, so resetting its tables does not turn
  // it on. A scenario that follows one using maintenance must begin normally.
  const on = await sentUntilAnswered(`${baseUrl}/__test/database-access`, {
    method: "POST",
    headers: { "x-test-control": token, "content-type": "application/json" },
    body: JSON.stringify({ off: false }),
  });
  if (on.status !== 200) {
    throw new Error(
      `The site would not turn access on: ${String(on.status)} ${await on.text()}`,
    );
  }
  // Asked again a few times: a request the last scenario's browser left in flight
  // can hold a table the reset needs, and is over in a moment.
  for (let attempt = 1; ; attempt++) {
    const answer = await sentUntilAnswered(`${baseUrl}/__test/reset`, {
      method: "POST",
      headers: { "x-test-control": token },
    });
    if (answer.status === 204) return;
    if (attempt === 5) {
      throw new Error(
        `The site would not forget: ${String(answer.status)} ${await answer.text()}`,
      );
    }
    await new Promise((later) => setTimeout(later, 300));
  }
};

/** Stops the site and drops its database, whatever state the run ended in. */
export const stop = async (): Promise<void> => {
  await endAnotherSite();
  await stopStandInGoogle();
  const running = child;
  child = undefined;
  if (running !== undefined && running.exitCode === null) {
    await new Promise<void>((done) => {
      running.once("exit", () => done());
      running.kill();
      setTimeout(done, 10_000);
    });
  }
  if (maintenance !== undefined) {
    for (const name of [databaseName, templateName]) {
      if (name !== undefined) {
        try {
          await maintenance.query(
            `drop database if exists "${name}" with (force)`,
          );
        } catch {
          // Left behind, and named so that it is known for what it is.
        }
      }
    }
    await maintenance.end();
  }
  if (folder !== undefined) rmSync(folder, { recursive: true, force: true });
  maintenance = databaseName = templateName = folder = undefined;
  starting = undefined;
};
