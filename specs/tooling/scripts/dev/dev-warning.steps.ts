import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

import type { SpecWorld } from "../../support/world.js";

// What predev runs, one command to each, and what the warning said, run as
// predev runs it, from the root of the repository.
interface Read {
  predev?: string[];
  said?: string;
}

const reads = new WeakMap<SpecWorld, Read>();

const read = (world: SpecWorld): Read => {
  let found = reads.get(world);
  if (found === undefined) {
    found = {};
    reads.set(world, found);
  }
  return found;
};

When(
  "the scripts npm runs for npm run dev are read",
  function (this: SpecWorld) {
    const manifest = JSON.parse(readFileSync("package.json", "utf8")) as {
      scripts: Record<string, string>;
    };
    const predev = manifest.scripts.predev;
    assert.ok(predev !== undefined, "package.json has no predev.");
    read(this).predev = predev.split("&&").map((command) => command.trim());
  },
);

When("the warning is shown", function (this: SpecWorld) {
  const shown = spawnSync(process.execPath, ["scripts/dev/dev-warning.mjs"], {
    encoding: "utf8",
  });
  assert.equal(shown.status, 0, shown.stderr);
  read(this).said = shown.stdout;
});

Then("the first thing predev runs is the warning", function (this: SpecWorld) {
  const predev = read(this).predev;
  assert.ok(predev !== undefined, "The scripts were not read.");
  assert.equal(predev[0], "node scripts/dev/dev-warning.mjs");
});

Then("the warning says {string}", function (this: SpecWorld, words: string) {
  const said = read(this).said;
  assert.ok(said !== undefined, "The warning was not shown.");
  assert.ok(said.includes(words), `The warning said:\n${said}`);
});
