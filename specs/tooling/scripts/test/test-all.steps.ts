import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { SpecWorld } from "../../support/world.js";

// The real script, run from the root of the repository as npm runs it, with
// what it was given as npm hands it on. Its PATH is an empty folder, and it is
// not told where npm is, which npm tells a script it runs and so told the run
// this is inside, so that a script that failed to refuse could not find npm
// and start the whole suite from inside this scenario: it says it could not
// run the first step instead, which is what "ran nothing" looks for.
interface Answer {
  readonly status: number | null;
  readonly said: string;
}

const answers = new WeakMap<SpecWorld, Answer>();

When("test-all is given {string}", function (this: SpecWorld, given: string) {
  const empty = mkdtempSync(join(tmpdir(), "test-all-"));
  const environment: NodeJS.ProcessEnv = { ...process.env, PATH: empty };
  delete environment.npm_execpath;
  try {
    const result = spawnSync(
      process.execPath,
      ["scripts/test/test-all.mjs", given],
      { encoding: "utf8", env: environment },
    );
    answers.set(this, {
      status: result.status,
      said: `${result.stdout}${result.stderr}`,
    });
  } finally {
    rmSync(empty, { recursive: true, force: true });
  }
});

const answer = (world: SpecWorld): Answer => {
  const given = answers.get(world);
  assert.ok(given !== undefined, "test-all was not run.");
  return given;
};

Then("test-all fails", function (this: SpecWorld) {
  assert.equal(answer(this).status, 1, answer(this).said);
});

Then("test-all says {string}", function (this: SpecWorld, text: string) {
  assert.ok(answer(this).said.includes(text), answer(this).said);
});

Then("test-all ran nothing", function (this: SpecWorld) {
  assert.ok(!answer(this).said.includes("npm run build"), answer(this).said);
});
