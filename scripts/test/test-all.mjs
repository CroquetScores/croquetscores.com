// Runs every feature, the tooling's and the site's, for npm test.
//
//   npm test
//
// It is a script rather than a chain in package.json because npm adds whatever
// follows npm test to the end of the script, and the end of that chain was
// cargo test, which took it as a filter on the tests' names: a run of a few of
// them read as passing as if it had been all of them. A run of all of them has
// nothing to be told, so it is given nothing (test-all.feature).
import { spawnSync } from "node:child_process";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(dirname(fileURLToPath(import.meta.url))));

const given = process.argv.slice(2);
if (given.length > 0) {
  console.error(
    `npm test takes no arguments, and was given: ${given.join(" ")}`,
  );
  console.error(
    "Give them to the runner they are for: npm run test:tooling -- …, npm run test:without-web -- … or npm run test:web -- …",
  );
  process.exit(1);
}

// The admin and the help first, since the scenarios of specs/web are run
// against what was built (docs/SETUP.md §8.3). The admin is built alongside the
// last build so that a site already running keeps the admin it serves. The
// tooling's features come before the site's because they take seconds and the
// site's take many minutes, so a failure among them is said soonest. The
// site's features are run in shards side by side, those of specs/web apart
// from the rest, since one runner runs all of them (test-without-web.feature,
// test-web.feature).
const steps = [
  "build:admin:alongside",
  "build:help",
  "test:tooling",
  "test:without-web",
  "test:web",
];
// npm says where its own CLI is when it runs a script, and that is run with
// this Node, since npm on Windows is npm.cmd, which is not found without a
// shell. Run by hand rather than by npm, npm is looked for on the PATH.
const npm =
  process.env.npm_execpath === undefined
    ? { command: "npm", arguments: [] }
    : { command: process.execPath, arguments: [process.env.npm_execpath] };
for (const [index, step] of steps.entries()) {
  const { status, signal, error } = spawnSync(
    npm.command,
    [...npm.arguments, "run", step],
    { cwd: root, stdio: "inherit" },
  );
  if (error !== undefined) {
    console.error(`npm run ${step} could not be run: ${error.message}`);
    process.exit(1);
  }
  // Stopped rather than failed, as by Ctrl+C, it is said as stopped, and this
  // stops the same way, so that it does not read as a scenario that failed.
  if (signal !== null) {
    console.error(`npm run ${step} was stopped by ${signal}.`);
    process.kill(process.pid, signal);
  }
  if (status !== 0) {
    // What was left unrun is named, so that a failure in a build is not read
    // as the scenarios having been run. The last step leaves nothing unrun,
    // and its runner has already said what failed.
    const unrun = steps.slice(index + 1);
    if (unrun.length > 0) {
      console.error(
        `npm run ${step} failed, so ${unrun.map((name) => `npm run ${name}`).join(", ")} ${unrun.length === 1 ? "was" : "were"} not run.`,
      );
    }
    process.exit(status ?? 1);
  }
}
