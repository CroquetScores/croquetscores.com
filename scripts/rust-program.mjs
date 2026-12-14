// Runs one of the Rust programs for an npm script, as
// `node --env-file-if-exists=.env scripts/rust-program.mjs croquetscores-backup [...]`,
// handing it whatever follows its name.
//
// The programs read their settings from the environment alone, and not from a
// .env beside them (rust/crates/web/src/bin/support/mod.rs), so node is started
// with --env-file-if-exists=.env and what it starts is given what that put in
// its environment. "If exists", since a program such as the build of the help
// needs no settings and a fresh clone has no .env until npm run dev:setup.
//
// Built by cargo first, so that a change to the Rust code is built before it is
// run, and then run itself. cargo is run in rust/, since rustup chooses the
// toolchain by the folder it is run in, and only there does it find
// rust/rust-toolchain.toml: run from the root with --manifest-path, it builds
// with whatever toolchain the computer has by default. The program is not run
// by `cargo run` in rust/, which would start it there too, where a file named
// from the root, as `npm run db:restore -- copy.dump` names one, is not found.
//
// On the server, where there is no Rust, the programs a deploy brought are run
// from rust/target/release instead (docs/website/deploying.md §1).
import { spawnSync } from "node:child_process";
import { constants } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const workspace = join(root, "rust");
const [program, ...given] = process.argv.slice(2);
if (program === undefined) {
  console.error("Name the program to run, as croquetscores-backup.");
  process.exit(2);
}

// Ctrl+C reaches the program and this alike, and the program may have work to
// finish when it is stopped, as the rebuild of the read models turns database
// access on again. So this does not end on it, as node would, but waits for the
// program and ends with whatever it ended with.
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => {});

// The status a shell gives a program ended by a signal, 128 and the signal's
// number, so that one that crashed or was killed is not read as success.
const statusOf = (result) =>
  result.status ?? 128 + (constants.signals[result.signal] ?? 0);

const built = spawnSync(
  "cargo",
  ["build", "--locked", "--quiet", "--bin", program],
  { cwd: workspace, stdio: "inherit" },
);
if (built.error !== undefined) {
  console.error(`cargo could not be started: ${built.error.message}`);
  process.exit(1);
}
if (statusOf(built) !== 0) process.exit(statusOf(built));

// Where cargo put it, which CARGO_TARGET_DIR moves, read as cargo reads it:
// from the folder cargo was run in.
const target = resolve(workspace, process.env.CARGO_TARGET_DIR ?? "target");
const ran = spawnSync(
  join(
    target,
    "debug",
    process.platform === "win32" ? `${program}.exe` : program,
  ),
  given,
  { stdio: "inherit" },
);
if (ran.error !== undefined) {
  console.error(`${program} could not be started: ${ran.error.message}`);
  process.exit(1);
}
process.exit(statusOf(ran));
