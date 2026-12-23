// What scripts/test/test-web.mjs and scripts/test/test-without-web.mjs share in
// running a suite in shards side by side: how many shards, the folder each
// writes to, and a program run with what it says written to a file, since
// several said at once would be read as none (test-web.feature,
// test-without-web.feature).
import { spawn } from "node:child_process";
import { closeSync, mkdirSync, openSync, rmSync, writeFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const root = dirname(dirname(dirname(fileURLToPath(import.meta.url))));

// Where the reports go, as scripts/test/cucumber.mjs and the runner of
// specs/web say.
export const reports = resolve(
  root,
  process.env.CUCUMBER_REPORTS_FOLDER ?? "reports",
);

export const refuse = (said) => {
  console.error(said);
  process.exit(1);
};

// How many shards, from what the script was told: --shards and a number, or
// nothing. Told nothing, half as many as the computer has cores, since a shard
// of either suite is more than one process, and no more than four, since every
// shard holds a dozen or more connections to the one Postgres, which takes a
// hundred by default.
export const shardsFrom = (given, script) => {
  if (given.length === 0) {
    return Math.min(4, Math.max(1, Math.floor(availableParallelism() / 2)));
  }
  const [option, told, ...rest] = given;
  if (option !== "--shards" || rest.length > 0) {
    refuse(
      `${script} is told nothing, or --shards and a number, not: ${given.join(" ")}`,
    );
  }
  if (told === undefined || !/^\d+$/.test(told) || Number(told) < 1) {
    refuse(
      `--shards is a whole number of at least 1, not ${told ?? "nothing"}`,
    );
  }
  return Number(told);
};

// A path as it is said: from the root of the repository where it is under it,
// with forward slashes.
export const said = (path) => {
  const fromRoot = relative(root, path);
  return (fromRoot.startsWith("..") ? path : fromRoot).replaceAll("\\", "/");
};

// How long something took, as a person reads it.
export const taken = (milliseconds) => {
  const seconds = Math.round(milliseconds / 1000);
  return seconds < 60
    ? `${seconds}s`
    : `${Math.floor(seconds / 60)}m ${String(seconds % 60).padStart(2, "0")}s`;
};

// The folder of the shards, under the reports, emptied first, so that what an
// earlier run left is not read as this one's, and a folder in it to each shard.
export const shardFolders = (name, shards) => {
  const folder = join(reports, name);
  rmSync(folder, { recursive: true, force: true });
  const each = Array.from({ length: shards }, (_, at) => {
    const one = join(folder, String(at + 1));
    mkdirSync(one, { recursive: true });
    return one;
  });
  return { folder, each };
};

// Runs a program with what it says added to the end of `output`, and settles
// with whether it passed. A program that cannot be started has said so there
// and failed.
export const runTo = (output, command, args, options) =>
  new Promise((finished) => {
    const written = openSync(output, "a");
    const child = spawn(command, args, {
      ...options,
      stdio: ["ignore", written, written],
    });
    // Node can say both that a child could not be run and that it exited, and
    // a program is ended once.
    let ended = false;
    const end = (passed) => {
      if (ended) return;
      ended = true;
      closeSync(written);
      finished(passed);
    };
    child.on("error", (error) => {
      writeFileSync(
        output,
        `${command} could not be started: ${error.message}\n`,
        {
          flag: "a",
        },
      );
      end(false);
    });
    child.on("exit", (status) => end(status === 0));
  });
