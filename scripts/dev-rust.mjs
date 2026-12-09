// npm run dev:rust: the Rust site on a development computer, as npm run dev is
// the TypeScript one. It migrates the database and then serves the site, with
// the settings in .env.
//
// The Rust programs read their settings from the environment alone, and not
// from a .env beside them as server.ts does (rust/crates/web/src/bin/site.rs),
// so node is started with --env-file=.env, and whatever it starts is given
// what that put in its environment.
//
// Run through cargo rather than from rust/target/debug, so that a change to
// the Rust code is built before it is served, and so that the program is found
// by its name on Windows, where it ends in .exe, as well as everywhere else.
// The migrations are applied first, as the specs of the website alone apply
// them before they start the site (SETUP.md §8.3), since the Rust site does
// not apply them itself.
//
// It does not watch for changes, as tsx watch does for npm run dev: the Rust
// site is stopped and this is run again, which builds only what changed.
import { spawnSync } from "node:child_process";
import { constants } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const manifest = join(root, "rust", "Cargo.toml");

// What the site is stopped with by whoever started it: Ctrl+C, or a terminal
// or an editor closing it.
const stoppedOnPurpose = new Set(["SIGINT", "SIGTERM"]);

// The status a shell gives a program ended by a signal, 128 and the signal's
// number, so that one that crashed or was killed is not read as success.
const statusOf = (result) =>
  result.status ?? 128 + (constants.signals[result.signal] ?? 0);

const run = (program) => {
  const result = spawnSync(
    "cargo",
    [
      "run",
      "--locked",
      "--quiet",
      "--manifest-path",
      manifest,
      "--bin",
      program,
    ],
    { cwd: root, stdio: "inherit" },
  );
  if (result.error !== undefined) {
    console.error(`cargo could not be started: ${result.error.message}`);
    process.exit(1);
  }
  return result;
};

// A migration stopped by any signal, Ctrl+C included, may have left the
// database part way, so the site is not started on it.
const migrated = statusOf(run("croquetscores-migrate"));
if (migrated !== 0) process.exit(migrated);

// Stopped with Ctrl+C, the site ends with a signal and no status, and that is
// how it is meant to stop, so it is not reported as a failure. Any other
// signal, such as a crash, is.
const served = run("croquetscores-site");
process.exit(
  served.status === null && stoppedOnPurpose.has(served.signal)
    ? 0
    : statusOf(served),
);
