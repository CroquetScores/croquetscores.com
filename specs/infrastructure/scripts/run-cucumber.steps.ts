import { After, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { SpecWorld } from "../../support/world.js";

// The real script, run from the root of the repository as npm runs it. Mostly
// what ends before Cucumber is started is asked of it here, so nothing is run
// that a Rust feature could reach, and a feature it is to refuse need not exist.
// Where Cucumber is started it is given --dry-run, which loads the steps and
// matches every line to one without carrying any out, so no site or database is
// started and a scenario here does not run another's. It is one process rather
// than a coordinator and its workers, and writes its reports to a folder of its
// own, so as not to write over those of the run it is inside.
interface Answer {
  readonly status: number | null;
  readonly said: string;
}

const answers = new WeakMap<SpecWorld, Answer>();
const reportsFolders = new WeakMap<SpecWorld, string>();

const ask = (world: SpecWorld, kind: string, ...named: string[]): void => {
  const reports = reportsFolders.get(world);
  const result = spawnSync(
    process.execPath,
    [
      "scripts/run-cucumber.mjs",
      kind,
      ...(reports === undefined ? [] : ["--dry-run", "--parallel", "0"]),
      ...named,
    ],
    {
      encoding: "utf8",
      env:
        reports === undefined
          ? process.env
          : { ...process.env, CUCUMBER_REPORTS_FOLDER: reports },
    },
  );
  answers.set(world, {
    status: result.status,
    said: `${result.stdout}${result.stderr}`,
  });
};

Given("the runner only tries the scenarios", function (this: SpecWorld) {
  reportsFolders.set(this, mkdtempSync(join(tmpdir(), "run-cucumber-")));
});

After(function (this: SpecWorld) {
  const reports = reportsFolders.get(this);
  if (reports !== undefined) rmSync(reports, { recursive: true, force: true });
});

// Worked out from the feature as it stands, so that what is written above its
// scenarios can change without this naming a line that is no longer one.
const scenarioLines = (feature: string): number[] =>
  readFileSync(feature, "utf8")
    .split(/\r?\n/)
    .flatMap((line, index) => (/^\s*Scenario:/.test(line) ? [index + 1] : []));

When(
  "the runner is asked for {string} and {string}",
  function (this: SpecWorld, kind: string, named: string) {
    ask(this, kind, named);
  },
);

// The kind of run, said apart from what it is asked for.
const kinds = new WeakMap<SpecWorld, string>();

Given("a changed run", function (this: SpecWorld) {
  kinds.set(this, "changed");
});

const kindOf = (world: SpecWorld): string => {
  const kind = kinds.get(world);
  assert.ok(kind !== undefined, "No kind of run was given.");
  return kind;
};

When(
  "the runner is asked for the whole of {string}",
  function (this: SpecWorld, feature: string) {
    ask(this, kindOf(this), feature);
  },
);

When(
  "the runner is asked for the first scenario of {string}",
  function (this: SpecWorld, feature: string) {
    const [first] = scenarioLines(feature);
    assert.ok(first !== undefined, `${feature} has no scenario.`);
    ask(this, kindOf(this), `${feature}:${first}`);
  },
);

When(
  "the runner is asked for the first two scenarios of {string}",
  function (this: SpecWorld, feature: string) {
    const [first, second] = scenarioLines(feature);
    assert.ok(second !== undefined, `${feature} has fewer than two scenarios.`);
    ask(this, kindOf(this), `${feature}:${first}:${second}`);
  },
);

When(
  "the runner is asked for {string}",
  function (this: SpecWorld, kind: string) {
    ask(this, kind);
  },
);

const answer = (world: SpecWorld): Answer => {
  const given = answers.get(world);
  assert.ok(given !== undefined, "The runner was not asked.");
  return given;
};

Then("the runner fails", function (this: SpecWorld) {
  assert.equal(answer(this).status, 1, answer(this).said);
});

Then("the runner passes", function (this: SpecWorld) {
  assert.equal(answer(this).status, 0, answer(this).said);
});

// Cucumber's own count, "1 scenario (1 skipped)" or "7 scenarios (7 skipped)",
// summed over the runs, since a feature of each family is a run of its own.
const scenariosRun = (said: string): number =>
  [...said.matchAll(/^(\d+) scenarios? \(/gm)].reduce(
    (total, [, count]) => total + Number(count),
    0,
  );

Then(
  "the runner ran {int} scenario(s)",
  function (this: SpecWorld, count: number) {
    assert.equal(scenariosRun(answer(this).said), count, answer(this).said);
  },
);

Then(
  "the runner ran more than {int} scenarios",
  function (this: SpecWorld, count: number) {
    assert.ok(scenariosRun(answer(this).said) > count, answer(this).said);
  },
);

Then("the runner says {string}", function (this: SpecWorld, text: string) {
  assert.ok(answer(this).said.includes(text), answer(this).said);
});

Then(
  "the runner does not say {string}",
  function (this: SpecWorld, text: string) {
    assert.ok(!answer(this).said.includes(text), answer(this).said);
  },
);
