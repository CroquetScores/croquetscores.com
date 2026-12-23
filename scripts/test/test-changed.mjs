// Runs the scenarios in the feature files this branch has touched, and no
// others. The whole suite takes long enough that running it after every change
// holds the work up, and nearly all of what it runs has nothing to do with the
// change in front of it. CI still runs every scenario on every pull request, so
// this narrows what is run while work is in hand, not what has to pass.
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { howToRunSiteFeatures, isToolingFeature } from "./tooling-specs.mjs";

const root = dirname(dirname(dirname(fileURLToPath(import.meta.url))));

const git = (...args) =>
  execFileSync("git", args, { cwd: root, encoding: "utf8" })
    .split("\n")
    .filter((line) => line.length > 0);

const hasRef = (ref) => {
  try {
    execFileSync(
      "git",
      ["rev-parse", "--verify", "--quiet", `${ref}^{commit}`],
      {
        cwd: root,
        stdio: "ignore",
      },
    );
    return true;
  } catch {
    return false;
  }
};

// What the branch is measured against. Everything here branches from main, and
// a branch's own commits are the ones main does not have — but the local main
// ref is only as fresh as the last fetch, and is routinely behind. Measuring
// against a stale one counts commits already on main as the branch's own,
// which was harmless while the worst of it was running a few scenarios too
// many, and is not harmless now that finding nothing to run can fail: a branch
// would be refused over source files somebody else wrote. So the remote's ref
// is preferred where there is one, and the local one is what a clone with no
// remote falls back to.
const base = hasRef("origin/main") ? "origin/main" : "main";

// A change can be in any of four places, and a feature half way through being
// written is usually in the last two. Deletions are filtered out: a feature
// that is gone has nothing left to run, and a file that is gone has nothing
// left to cover.
const changedIn = (...pathspec) =>
  new Set([
    ...git(
      "diff",
      "--name-only",
      "--diff-filter=d",
      `${base}...HEAD`,
      "--",
      ...pathspec,
    ),
    ...git(
      "diff",
      "--name-only",
      "--diff-filter=d",
      "--cached",
      "--",
      ...pathspec,
    ),
    ...git("diff", "--name-only", "--diff-filter=d", "--", ...pathspec),
    ...git("ls-files", "--others", "--exclude-standard", "--", ...pathspec),
  ]);

// A feature said as run-cucumber.mjs says it, from the root of the repository
// whatever way it was written, so that "./specs/domain/..." and a path with
// backslashes are the same feature here as they are there, and the lines on
// the end are let go.
const fromRoot = (feature) =>
  relative(root, resolve(root, feature.replace(/(:\d+)+$/, ""))).replaceAll(
    "\\",
    "/",
  );

// Anything named on the command line, for a change under /src that no feature
// file changed alongside. A switch is not a feature file, and passing one on as
// though it were leaves cucumber to refuse it several lines later: it is
// refused here instead, where what is wrong with it can be said.
const named = process.argv.slice(2);
const switches = named.filter((argument) => argument.startsWith("-"));
if (switches.length > 0) {
  console.error(
    `This takes feature files to run, and nothing else. It was given ${switches.join(", ")}.`,
  );
  console.error(
    "Name a feature to run it: npm run test:changed -- specs/.../Thing.feature",
  );
  process.exit(1);
}

// A feature named by hand that is not there. Cucumber finds no scenario in it,
// says so, and answers that nothing failed, which is the one thing this script
// exists to stop: a run of nothing must not read as passing. A path with a
// line number on the end names the same file.
const missing = named.filter(
  (feature) => !existsSync(resolve(root, feature.replace(/(:\d+)+$/, ""))),
);
if (missing.length > 0) {
  console.error(
    `There is no such feature file: ${missing.join(", ")}. Nothing was run.`,
  );
  process.exit(1);
}

// A line number on the end of a path names one scenario, and cucumber wants
// the line that scenario begins on: a line anywhere else in it — a step, the
// narrative above it, a line past the end of the file — matches no scenario,
// so cucumber runs nothing and has nothing to complain about. That is the same
// green run of nothing as a path that was never there, and it is caught the
// same way.
//
// A scenario made from an outline begins on its row of the Examples table
// instead, which is the line that tells the outline's runs apart, so a table
// row counts as naming one. The header row names none, and is let through
// rather than picked apart: this is here to catch a line that plainly names no
// scenario, not to work out for itself what cucumber would make of every line.
const namesAScenario =
  /^\s*((Scenario|Scenario Outline|Scenario Template|Example):|\|)/;
// Cucumber takes several lines to a path, "x.feature:12:30", and each is held
// to that.
const namesNoScenario = named.filter((feature) => {
  const numbered = /(:\d+)+$/.exec(feature);
  if (numbered === null) return false;
  const lines = readFileSync(
    resolve(root, feature.replace(/(:\d+)+$/, "")),
    "utf8",
  ).split(/\r?\n/);
  return numbered[0]
    .slice(1)
    .split(":")
    .map(Number)
    .some(
      (wanted) =>
        wanted > lines.length || !namesAScenario.test(lines[wanted - 1] ?? ""),
    );
});
if (namesNoScenario.length > 0) {
  console.error(
    `No scenario is named by: ${namesNoScenario.join(", ")}. Nothing was run.`,
  );
  console.error(
    "A line number names the scenario that line falls in, and that line falls in none.",
  );
  process.exit(1);
}

// A feature file this branch changed and has since done away with — deleted or
// renamed in the working tree after the commit that touched it — is still in
// the diff against the base and is no longer on disk. Cucumber finds no
// scenario in a path that is not there, says so among its output, and reports
// that nothing failed, so the whole feature is skipped and the run reads as
// green. That is the same fault as a path named by hand that was never there,
// and it is caught in the same place.
//
// Dropped rather than refused, because the branch plainly meant it to go. What
// is left, and whether running none of it may pass, is decided below.
//
// A feature named by hand with lines is run for those scenarios alone, so the
// same file changed on the branch is not sent on whole beside it.
const namedFiles = new Set(named.map(fromRoot));
const changed = new Set([
  ...[...changedIn("*.feature")].filter(
    (feature) =>
      existsSync(join(root, feature)) && !namedFiles.has(fromRoot(feature)),
  ),
  ...named,
]);

// The site's features are carried out by cargo and not by Cucumber for JavaScript,
// which has no steps for them and would fail on every scenario. They are left
// out of what is sent on, and said so, with the one command that does run them:
// this script does not start cargo, so each kind of run stays one tool's. Every
// feature is the site's but the tooling's (scripts/test/tooling-specs.mjs).
const isSites = (feature) => !isToolingFeature(fromRoot(feature));
const siteFeatures = [...changed].filter(isSites);
for (const feature of siteFeatures) changed.delete(feature);
if (siteFeatures.length > 0) {
  console.log(
    `Skipped ${siteFeatures.length} feature file${siteFeatures.length === 1 ? "" : "s"} of the site's, which Cucumber for JavaScript does not run:`,
  );
  for (const feature of siteFeatures.sort()) console.log(`  ${feature}`);
  console.log(howToRunSiteFeatures);
  console.log("");
}

// What is said where no feature is left to run, which is not that none changed
// when one of the site's did and was left out above.
const noFeatureChanged =
  siteFeatures.length > 0
    ? "No feature file that Cucumber for JavaScript runs has changed"
    : "No feature file has changed";

const listed = (files) => {
  for (const file of [...files].sort()) console.error(`  ${file}`);
  console.error("");
};

// Code that changed with no feature file beside it is the one case where
// running nothing must not read as passing: the scenarios covering it exist,
// and the run simply did not find them by looking at what changed. The site,
// the admin and the help, which the site's features check and build, are all
// in src/, what the site reads that is not code is in data/, and step
// definitions count as much as any of them — a branch can rewrite a
// steps file without touching the feature it belongs to, and that is a change
// to how the scenarios are carried out with nothing run to show for it. A
// branch that touched none of them, such as one that only changed documents or
// settings, has genuinely nothing to run.
//
// What is under src/ and data/ is the site's, the admin's and the help's,
// which only the site's features cover, so no feature named here can cover it:
// what is said of it points to cargo instead. A steps file in TypeScript is the
// tooling's, which one named here can.
const siteCode = changedIn("src/*", "data/*");
const toolingCode = changedIn("specs/*.ts");
const code = new Set([...siteCode, ...toolingCode]);

// A change under a spec's support reaches further than its own feature, as
// AI.md says: scripts/test/cucumber.mjs imports every support folder on every
// run, so there is no one feature to name, and every feature of the tooling is
// named instead. Only the TypeScript support is counted, specs/tooling/support, since only the
// tooling's scenarios are run here, and every one of them loads it.
const reaching = [...code].filter((file) =>
  /^specs\/(.*\/)?support\//.test(file),
);

if (changed.size === 0) {
  // Only the site's features changed, and all of them were skipped above. Nothing was
  // run, and a run of nothing must not read as passing, so it is not a pass.
  if (siteFeatures.length > 0 && reaching.length === 0 && code.size === 0) {
    console.error(
      "Every feature file that changed is one of the site's, so nothing was run here.",
    );
    process.exit(1);
  }

  if (reaching.length > 0) {
    console.error(
      `${noFeatureChanged} against ${base}, and what did change is loaded by every spec:`,
    );
    listed(reaching);
    console.error(
      "This reaches further than one feature, so run every feature of the tooling: npm run test:tooling",
    );
    process.exit(1);
  }

  if (code.size > 0) {
    console.error(
      `${noFeatureChanged} against ${base}, but ${code.size} file${code.size === 1 ? " has" : "s have"}:`,
    );
    listed(code);
    if (toolingCode.size > 0) {
      console.error(
        "Name the feature that covers the change: npm run test:changed -- specs/.../Thing.feature",
      );
    }
    if (siteCode.size > 0) {
      console.error(
        `What is under src/ is covered by the site's features, which cargo carries out and not this. ${howToRunSiteFeatures}`,
      );
    }
    process.exit(1);
  }

  console.log(
    `No feature file has changed against ${base}, and no code has either, so there is nothing to run.`,
  );
  console.log(
    "Name one to run it anyway: npm run test:changed -- specs/.../Thing.feature",
  );
  process.exit(0);
}

// A change under a spec's support reaches every spec whether or not a feature
// changed beside it, so it is said here as well as where nothing was found to
// run. It is said rather than refused: there is a narrowed run to make, and
// what the whole suite would add is the reader's to weigh.
if (reaching.length > 0) {
  console.error("What changed under a spec's support is loaded by every spec:");
  listed(reaching);
  console.error(
    "That reaches further than the features below, so run every feature of the tooling as well: npm run test:tooling",
  );
  console.error("");
}

const features = [...changed].sort();
console.log(
  `Running ${features.length} feature file${features.length === 1 ? "" : "s"} against ${base}:`,
);
for (const feature of features) console.log(`  ${feature}`);
console.log("");

const { status, error } = spawnSync(
  process.execPath,
  [join(root, "scripts", "test", "run-cucumber.mjs"), "changed", ...features],
  { cwd: root, stdio: "inherit" },
);

// A run that never started is not a run that failed, and saying so is the
// difference between looking at the scenarios and looking at the install.
if (error !== undefined) {
  console.error(`The scenarios could not be run: ${error.message}`);
  console.error("Check that dependencies are installed: npm install");
  process.exit(1);
}

process.exit(status ?? 1);
