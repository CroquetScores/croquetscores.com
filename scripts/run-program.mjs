// Runs one of the site's programs for an npm script, as
// `node --env-file-if-exists=.env scripts/run-program.mjs croquetscores-backup [...]`,
// handing it whatever follows its name.
//
// The programs read their settings from the environment alone, and not from a
// .env beside them (src/crates/web/src/bin/support/mod.rs), so node is started
// with --env-file-if-exists=.env and what it starts is given what that put in
// its environment. "If exists", since a program such as the build of the help
// needs no settings, a fresh clone has no .env until npm run dev:setup, and the
// server has none: there the settings are given to the whole command, as
// `withsettings npm run db:access -- on` (docs/operations/deploying.md §1).
//
// On a developer's computer it is built by cargo first, so that a change to the
// code is built before it is run, and then run itself. cargo is run in
// src/, since rustup chooses the toolchain by the folder it is run in, and only
// there does it find src/rust-toolchain.toml: run from the root with
// --manifest-path, it builds with whatever toolchain the computer has by
// default. The program is not run by `cargo run` in src/, which would start it
// there too, where a file named from the root, as
// `npm run db:restore -- copy.dump` names one, is not found.
//
// The server has no cargo, on purpose, and runs the programs a deploy brought
// into src/target/release, built by GitHub for the commit. Where they are
// there, the one asked for is run and nothing is built. They are known by the
// file commit beside them, which only a deploy brings, and not by the folder,
// which a developer's own `cargo build --release` makes too: an old program of
// theirs would otherwise be run in place of a build of the code in front of
// them. Programs of another commit than the checkout's are refused, as the
// deploy refuses them, since a program of another commit may not know the
// database the checkout's migrations made (run-program.feature).
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { constants } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// The status a shell gives a program ended by a signal, 128 and the signal's
// number, so that one that crashed or was killed is not read as success.
const statusOf = (result) =>
  result.status ?? 128 + (constants.signals[result.signal] ?? 0);

const fileOf = (program) =>
  process.platform === "win32" ? `${program}.exe` : program;

// An argument as a shell on the server would need it typed, so that the line
// said can be pasted as it is.
const typed = (argument) =>
  /^[\w./:=@%+,-]+$/.test(argument)
    ? argument
    : `'${argument.replaceAll("'", `'\\''`)}'`;

/**
 * Runs `program` with `given` from the repository at `root`, and gives the
 * status the script ends with. Whatever is started is started by `spawn`, as
 * spawnSync, and whatever is said to the person is said by `say`, so that the
 * scenarios can stand in for cargo, git and the program alike.
 */
export const runProgram = ({ root, program, given, env, spawn, say }) => {
  const workspace = join(root, "src");
  const release = join(workspace, "target", "release");
  const commit = join(release, "commit");

  if (existsSync(commit)) {
    const deployed = readFileSync(commit, "utf8").trim();
    const asked = spawn("git", ["rev-parse", "HEAD"], {
      cwd: root,
      encoding: "utf8",
    });
    const checkout = asked.status === 0 ? `${asked.stdout}`.trim() : "";
    if (checkout === "") {
      say(
        `git could not say which commit is checked out, so the programs in src/target/release, built from ${deployed}, are not run.`,
      );
      return 1;
    }
    if (checkout !== deployed) {
      say(
        `The programs in src/target/release were built from ${deployed}, and the checkout is at ${checkout}. Deploy the programs of the checkout's commit (docs/operations/deploying.md §2), or check out ${deployed} again.`,
      );
      return 1;
    }
    return started(join(release, fileOf(program)), {
      program,
      given,
      spawn,
      say,
    });
  }

  const built = spawn(
    "cargo",
    ["build", "--locked", "--quiet", "--bin", program],
    {
      cwd: workspace,
      stdio: "inherit",
    },
  );
  if (built.error !== undefined) {
    say(
      built.error.code === "ENOENT"
        ? `This computer has no cargo to build ${program} with, and no deploy has brought it. On the server, run it by its own name:\n  withsettings ${["src/target/release/" + program, ...given].map(typed).join(" ")}`
        : `cargo could not be started: ${built.error.message}`,
    );
    return 1;
  }
  if (statusOf(built) !== 0) return statusOf(built);

  // Where cargo put it, which CARGO_TARGET_DIR moves, read as cargo reads it:
  // from the folder cargo was run in.
  const target = resolve(workspace, env.CARGO_TARGET_DIR ?? "target");
  return started(join(target, "debug", fileOf(program)), {
    program,
    given,
    spawn,
    say,
  });
};

const started = (path, { program, given, spawn, say }) => {
  const ran = spawn(path, given, { stdio: "inherit" });
  if (ran.error !== undefined) {
    say(`${program} could not be started: ${ran.error.message}`);
    return 1;
  }
  return statusOf(ran);
};

// Run, rather than imported by the scenarios. Compared as the real paths of
// both, since node gives the path it was started by as it was typed, and the
// module's own as it is on the disk: started through a symlink, or by a drive
// letter in another case, the two differ, and the script would end having run
// nothing and said nothing, as if what it was asked to do had been done.
const startedByNode =
  process.argv[1] !== undefined &&
  realpathSync.native(process.argv[1]) ===
    realpathSync.native(fileURLToPath(import.meta.url));

if (startedByNode) {
  const [program, ...given] = process.argv.slice(2);
  if (program === undefined) {
    console.error("Name the program to run, as croquetscores-backup.");
    process.exit(2);
  }

  // Ctrl+C reaches the program and this alike, and the program may have work
  // to finish when it is stopped, as the rebuild of the read models turns
  // database access on again. So this does not end on it, as node would, but
  // waits for the program and ends with whatever it ended with.
  for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => {});

  process.exit(
    runProgram({
      root: dirname(dirname(fileURLToPath(import.meta.url))),
      program,
      given,
      env: process.env,
      spawn: spawnSync,
      say: (words) => console.error(words),
    }),
  );
}
