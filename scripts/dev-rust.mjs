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
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const manifest = join(root, "rust", "Cargo.toml");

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
  // Stopped with Ctrl+C, the site ends with a signal and no status, and that
  // is how it is meant to stop, so it is not reported as a failure.
  return result.status ?? 0;
};

const migrated = run("croquetscores-migrate");
if (migrated !== 0) process.exit(migrated);
process.exit(run("croquetscores-site"));
