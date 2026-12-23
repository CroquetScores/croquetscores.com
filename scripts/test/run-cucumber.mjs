// Runs the scenarios of the repository's own tooling with Cucumber for
// JavaScript, which are the only ones it carries out: every other feature under
// specs/ is the site's, and cargo carries it out
// (scripts/test/tooling-specs.mjs).
//
//   node scripts/test/run-cucumber.mjs default --parallel 2
//
// The first word is the kind of run: default, every feature of the tooling, or
// changed, which is given feature files to run and runs those and no others.
// Whatever else follows is handed to Cucumber.
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { startMinutes, stallMinutes } from "./stall-limit.mjs";
import { howToRunSiteFeatures, isToolingFeature } from "./tooling-specs.mjs";

const root = dirname(dirname(dirname(fileURLToPath(import.meta.url))));
// Where the reports go, as scripts/test/cucumber.mjs says.
const reports = resolve(root, process.env.CUCUMBER_REPORTS_FOLDER ?? "reports");
const require = createRequire(import.meta.url);

const [kind = "default", ...rest] = process.argv.slice(2);
const kinds = ["default", "changed"];
if (!kinds.includes(kind)) {
  console.error(`The first word is one of ${kinds.join(", ")}, not ${kind}.`);
  process.exit(1);
}

// Asked before anything is started, so that a limit set wrongly is a refusal
// and not a trace from Cucumber loading the formatter.
try {
  stallMinutes();
  startMinutes();
} catch (refusal) {
  console.error(refusal.message);
  process.exit(1);
}

// Node is spawned against tsx's own entry point, for the reason in
// scripts/test/test-changed.mjs.
const tsx = require.resolve("tsx/cli");
const cucumberPackage = require.resolve("@cucumber/cucumber/package.json");
const cucumber = join(
  dirname(cucumberPackage),
  require(cucumberPackage).bin["cucumber-js"],
);

const changed = kind === "changed";
// The site's features are carried out by cargo, and Cucumber for
// JavaScript has no steps for them, so they are said and left out, whichever
// kind of run it is. A path may end in :line, or in several, to name scenarios,
// which is not a path that ends in .feature and is told apart here for that
// reason.
const namesAFeature = (argument) => /\.feature(:\d+)*$/.test(argument);
// Said from the root of the repository whatever way it was given, and without
// a line, since a path written "./specs/tooling/..." or in full is the
// same feature, and must be told to be the tooling's or the site's alike.
const fromRoot = (feature) =>
  relative(root, resolve(root, feature.replace(/(:\d+)+$/, ""))).replaceAll(
    "\\",
    "/",
  );
const namesASiteFeature = (argument) =>
  namesAFeature(argument) && !isToolingFeature(fromRoot(argument));
const skippedSite = rest.filter(namesASiteFeature);
const given = rest.filter((argument) => !namesASiteFeature(argument));
if (skippedSite.length > 0) {
  console.log(
    `Skipped ${skippedSite.length} feature file(s) of the site's, which cargo runs. ${howToRunSiteFeatures}`,
  );
  // Asked for nothing but those, a run that left them out has run nothing, and
  // a run of nothing must not read as passing, which is the one thing this
  // exists to stop. Cucumber would otherwise be told to run every feature.
  if (!given.some(namesAFeature)) {
    console.error(
      "Every feature file given is one of the site's, so nothing was run here.",
    );
    process.exit(1);
  }
}
const features = given.filter(namesAFeature);
const options = given.filter((argument) => !namesAFeature(argument));
// A changed run runs the features it names and no others, so one that names
// none would run nothing and read as passing.
if (changed && features.length === 0) {
  console.error("No feature file was given, so nothing was run here.");
  process.exit(1);
}
// A kind of run over every feature has Cucumber find them, from its profile; a
// changed one names them.
const run = changed
  ? { profile: "changed", arguments: [...options, ...features] }
  : { profile: kind, arguments: given };

// Cucumber registers the loader in scripts/test/cucumber.mjs with
// module.register(), which Node deprecates (DEP0205), and it does so in the
// main thread and again in every worker, so each run printed the warning seven
// times over. Cucumber is at its latest release and has no other way to hand a
// worker tsx, so that warning, and only that one, is turned off, in
// NODE_OPTIONS so that the workers have it too. Remove this when Cucumber moves
// to module.registerHooks().
const quietedEnvironment = {
  ...process.env,
  NODE_OPTIONS:
    `${process.env.NODE_OPTIONS ?? ""} --disable-warning=DEP0205`.trim(),
};

// How long a run took, as a person reads it.
const taken = (milliseconds) => {
  const seconds = Math.round(milliseconds / 1000);
  return seconds < 60
    ? `${seconds}s`
    : `${Math.floor(seconds / 60)}m ${String(seconds % 60).padStart(2, "0")}s`;
};

// Where a profile writes its HTML report, read from the profile itself so that
// the name is said once, in scripts/test/cucumber.mjs.
const profiles = await import("./cucumber.mjs");
const reportOf = (profile) =>
  (profiles[profile] ?? profiles.default).format
    .find((format) => format.startsWith("html:"))
    ?.slice("html:".length)
    .replace(/^"(.*)"$/, "$1");

const started = Date.now();
const { status, error } = spawnSync(
  process.execPath,
  [
    tsx,
    cucumber,
    "--config",
    "scripts/test/cucumber.mjs",
    "--profile",
    run.profile,
    ...run.arguments,
  ],
  { cwd: root, stdio: "inherit", env: quietedEnvironment },
);
if (error !== undefined) {
  console.error(`The scenarios could not be run: ${error.message}`);
  process.exit(1);
}
const worst = status ?? 1;
const passed = worst === 0;
const report = reportOf(run.profile);

// What was run, whether it passed, and how long it took, said at the end where
// the progress bar leaves off, and kept in reports/test-times.txt so that runs
// can be compared. A failure says where its report is.
const total = `Total ${taken(Date.now() - started)}: ${passed ? "passed" : "FAILED"}`;
console.log(
  `\n${passed || report === undefined ? total : `${total}  report: ${report}`}`,
);
try {
  mkdirSync(reports, { recursive: true });
  appendFileSync(
    join(reports, "test-times.txt"),
    `${new Date().toISOString()}  ${kind}  ${total}\n`,
  );
} catch {
  // Keeping the times is a convenience, and never what fails a run.
}
process.exit(worst);
