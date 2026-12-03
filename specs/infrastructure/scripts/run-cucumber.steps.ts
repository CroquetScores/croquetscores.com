import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { spawnSync } from "node:child_process";

import type { SpecWorld } from "../../support/world.js";

// The real script, run from the root of the repository as npm runs it. Only
// what ends before Cucumber is started is asked of it here, so nothing is run
// that a Rust feature could reach, and no feature has to exist for it to name.
interface Answer {
  readonly status: number | null;
  readonly said: string;
}

const answers = new WeakMap<SpecWorld, Answer>();

const ask = (world: SpecWorld, ...named: string[]): void => {
  const result = spawnSync(
    process.execPath,
    ["scripts/run-cucumber.mjs", ...named],
    { encoding: "utf8" },
  );
  answers.set(world, {
    status: result.status,
    said: `${result.stdout}${result.stderr}`,
  });
};

When(
  "the runner is asked for {string} and {string}",
  function (this: SpecWorld, kind: string, named: string) {
    ask(this, kind, named);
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

Then("the runner says {string}", function (this: SpecWorld, text: string) {
  assert.ok(answer(this).said.includes(text), answer(this).said);
});

Then(
  "the runner does not say {string}",
  function (this: SpecWorld, text: string) {
    assert.ok(!answer(this).said.includes(text), answer(this).said);
  },
);
