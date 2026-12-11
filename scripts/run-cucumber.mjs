// Runs one kind of scenario twice: the in-process specs, and then the black-box
// ones in `specs/web`. They are two runs because they define steps in the same
// words and cannot be loaded together (scripts/cucumber.mjs says why). The
// second is run even when the first fails, so that one report says everything
// that is wrong, and the exit status is the worse of the two.
//
//   node scripts/run-cucumber.mjs nodb --parallel 2 --shard 1/4
//
// The first word is the kind of run: default, nodb, db, browser or nobrowser,
// or changed or changed-browser, which are given feature files to run and send
// each to the family it belongs to, running a family only if it was given one.
// Whatever else follows is handed to Cucumber for each run.
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { startMinutes, stallMinutes } from "./stallLimit.mjs";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
// Where the reports go, as scripts/cucumber.mjs says.
const reports = resolve(root, process.env.CUCUMBER_REPORTS_FOLDER ?? "reports");
const require = createRequire(import.meta.url);

const [kind = "default", ...rest] = process.argv.slice(2);
const kinds = [
  "default",
  "nodb",
  "db",
  "browser",
  "nobrowser",
  "changed",
  "changed-browser",
];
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
// scripts/test-changed.mjs.
const tsx = require.resolve("tsx/cli");
const cucumberPackage = require.resolve("@cucumber/cucumber/package.json");
const cucumber = join(
  dirname(cucumberPackage),
  require(cucumberPackage).bin["cucumber-js"],
);

const changed = kind.startsWith("changed");
// Rust features are carried out by cargo (npm run test:rust), and Cucumber for
// JavaScript has no steps for them, so they are said and left out, whichever
// kind of run it is. A path may end in :line, or in several, to name scenarios,
// which is not a path that ends in .feature and is told apart here for that
// reason.
const namesAFeature = (argument) => /\.feature(:\d+)*$/.test(argument);
// Said from the root of the repository whatever way it was given, and without
// a line, since a path written "./specs/web/..." or in full is the same feature
// and must be run by the same family: the other would not load its steps, and
// would report that nothing was wrong.
const fromRoot = (feature) =>
  relative(root, resolve(root, feature.replace(/(:\d+)+$/, ""))).replaceAll(
    "\\",
    "/",
  );
const namesARustFeature = (argument) =>
  namesAFeature(argument) && fromRoot(argument).startsWith("specs/rust/");
const skippedRust = rest.filter(namesARustFeature);
const given = rest.filter((argument) => !namesARustFeature(argument));
if (skippedRust.length > 0) {
  console.log(
    `Skipped ${skippedRust.length} Rust feature file(s), which are run by: npm run test:rust`,
  );
  // Asked for nothing but those, a run that left them out has run nothing, and
  // a run of nothing must not read as passing, which is the one thing this
  // exists to stop. Cucumber would otherwise be told to run every feature.
  if (!given.some(namesAFeature)) {
    console.error(
      "Every feature file given is a Rust one, so nothing was run here.",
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
const isWeb = (feature) => fromRoot(feature).startsWith("specs/web/");

// What the last run's sites were asked, which npm run test:routes reads, is
// emptied before this one begins, so that a route whose only scenario has gone
// is not still counted as asked. The workers write it as they end, and a run of
// some of the features leaves what that run reached and no more. A run refused
// above has begun nothing, and leaves the last one's as they were.
rmSync(join(reports, "route-hits"), { recursive: true, force: true });

// The profile and the arguments of each run. A kind of run over every feature
// has Cucumber find them; a changed one names them, and the browser kind of it
// only the scenarios that are browser ones.
const runs = changed
  ? [
      {
        profile: "changed",
        arguments: [
          ...options,
          ...(kind === "changed-browser" ? ["--tags", "@browser"] : []),
          ...features.filter((feature) => !isWeb(feature)),
        ],
        wanted: features.some((feature) => !isWeb(feature)),
      },
      {
        profile: "webChanged",
        arguments: [
          ...options,
          ...(kind === "changed-browser" ? ["--tags", "@browser"] : []),
          ...features.filter(isWeb),
        ],
        wanted: features.some(isWeb),
      },
    ]
  : [
      { profile: kind, arguments: given, wanted: true },
      {
        profile: `web${kind[0].toUpperCase()}${kind.slice(1)}`,
        arguments: given,
        wanted: true,
      },
    ];

// Cucumber registers the loader in scripts/cucumber.mjs with module.register(),
// which Node deprecates (DEP0205), and it does so in the main thread and again in
// every worker, so each run printed the warning seven times over. Cucumber is at
// its latest release and has no other way to hand a worker tsx, so that warning,
// and only that one, is turned off, in NODE_OPTIONS so that the workers have it
// too. Remove this when Cucumber moves to module.registerHooks().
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
// the name is said once, in scripts/cucumber.mjs.
const profiles = await import("./cucumber.mjs");
const reportOf = (profile) =>
  (profiles[profile] ?? profiles.default).format
    .find((format) => format.startsWith("html:"))
    ?.slice("html:".length)
    .replace(/^"(.*)"$/, "$1");

const results = [];
const started = Date.now();
let worst = 0;
for (const { profile, arguments: given, wanted } of runs) {
  if (!wanted) continue;
  const began = Date.now();
  const { status, error } = spawnSync(
    process.execPath,
    [
      tsx,
      cucumber,
      "--config",
      "scripts/cucumber.mjs",
      "--profile",
      profile,
      ...given,
    ],
    { cwd: root, stdio: "inherit", env: quietedEnvironment },
  );
  if (error !== undefined) {
    console.error(`The scenarios could not be run: ${error.message}`);
    process.exit(1);
  }
  worst = Math.max(worst, status ?? 1);
  results.push({
    // The in-process specs and the black-box ones, which the profile's name
    // tells apart.
    family: profile.startsWith("web") ? "web" : "in-process",
    passed: status === 0,
    time: Date.now() - began,
    report: reportOf(profile),
  });
}

// What was run, whether it passed, and how long it took, said at the end where
// the progress bar leaves off, and kept in reports/test-times.txt so that runs
// can be compared. A failure says where its report is.
const lines = results.map(
  ({ family, passed, time, report }) =>
    `  ${family.padEnd(10)}  ${passed ? "passed" : "FAILED"}  ${taken(time).padStart(8)}` +
    (passed || report === undefined ? "" : `  report: ${report}`),
);
const total = `Total ${taken(Date.now() - started)}: ${worst === 0 ? "passed" : "FAILED"}`;
console.log(`\n${[...lines, total].join("\n")}`);
try {
  mkdirSync(reports, { recursive: true });
  appendFileSync(
    join(reports, "test-times.txt"),
    `${new Date().toISOString()}  ${kind}  ${results
      .map(
        ({ family, passed, time }) =>
          `${family} ${passed ? "passed" : "FAILED"} ${taken(time)}`,
      )
      .join(", ")}  ${total}\n`,
  );
} catch {
  // Keeping the times is a convenience, and never what fails a run.
}
process.exit(worst);
