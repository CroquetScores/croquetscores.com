import { After, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { availableParallelism, tmpdir } from "node:os";
import { join } from "node:path";

import type { SpecWorld } from "../../support/world.js";

// The real script, run from the root of the repository, with a stand-in for the
// runner of specs/web: a script of the scenario's own that records what it was
// told and when, waits until every shard has started, so that shards run side
// by side can be seen to whatever the machine's load, and keeps or fails as the
// scenario said that shard does. Its reports go to a
// folder of the scenario's, so that the repository's own are not written over;
// a path the feature says is under "reports" is under that folder.
interface Shard {
  readonly share: string;
  readonly reports: string;
  readonly started: number;
  readonly finished: number;
}

interface Run {
  readonly folder: string;
  // What each share does other than pass: fail a scenario, or fail naming none.
  readonly plan: Record<string, { fails?: string; failsUnnamed?: boolean }>;
  answer?: { status: number | null; said: string };
}

const runs = new WeakMap<SpecWorld, Run>();

const STAND_IN = `
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const share = process.argv[process.argv.indexOf("--shard") + 1];
const count = Number(share.split("/")[1]);
const reports = process.env.CUCUMBER_REPORTS_FOLDER;
const plan = JSON.parse(process.env.TEST_WEB_PLAN)[share] ?? {};
const started = Date.now();
appendFileSync(process.env.TEST_WEB_STARTS, share + "\\n");
const startedSoFar = () => readFileSync(process.env.TEST_WEB_STARTS, "utf8").split("\\n").filter(Boolean).length;
// Shards run one after another never all start, so it gives up after a while
// rather than waiting for ever, and the scenario that asks says so.
while (startedSoFar() < count && Date.now() - started < 10000) {
  await new Promise((done) => setTimeout(done, 20));
}
mkdirSync(reports, { recursive: true });
writeFileSync(join(reports, "web-failed.txt"), plan.fails === undefined ? "" : plan.fails + "\\n");
mkdirSync(join(reports, "route-hits"), { recursive: true });
writeFileSync(join(reports, "route-hits", "stand-in-" + share.replace("/", "-of-") + ".json"), JSON.stringify([["GET", "/" + share]]));
appendFileSync(process.env.TEST_WEB_RECORD, JSON.stringify({ share, reports, started, finished: Date.now() }) + "\\n");
process.exit(plan.fails === undefined && !plan.failsUnnamed ? 0 : 1);
`;

const run = (world: SpecWorld): Run => {
  let made = runs.get(world);
  if (made === undefined) {
    const folder = mkdtempSync(join(tmpdir(), "test-web-"));
    writeFileSync(join(folder, "stand-in.mjs"), STAND_IN);
    writeFileSync(join(folder, "record.txt"), "");
    writeFileSync(join(folder, "starts.txt"), "");
    made = { folder, plan: {} };
    runs.set(world, made);
  }
  return made;
};

After(function (this: SpecWorld) {
  const made = runs.get(this);
  if (made !== undefined) rmSync(made.folder, { recursive: true, force: true });
});

const reportsOf = (made: Run): string => join(made.folder, "reports");

// A path with forward slashes, as the script says one, whatever the computer's
// own are.
const slashed = (path: string): string => path.replaceAll("\\", "/");

// A path the feature says from "reports", as it is for this scenario.
const placed = (world: SpecWorld, text: string): string =>
  text.replace(/^reports(?=\/|$)/, slashed(reportsOf(run(world))));

Given(
  "shard {string} fails {string}",
  function (this: SpecWorld, share: string, line: string) {
    run(this).plan[share] = { fails: line };
  },
);

Given(
  "shard {string} fails without naming a scenario",
  function (this: SpecWorld, share: string) {
    run(this).plan[share] = { failsUnnamed: true };
  },
);

const testWeb = (world: SpecWorld, told: string[]): void => {
  const made = run(world);
  const result = spawnSync(
    process.execPath,
    ["scripts/test/test-web.mjs", ...told],
    {
      encoding: "utf8",
      env: {
        ...process.env,
        TEST_WEB_RUNNER: join(made.folder, "stand-in.mjs"),
        TEST_WEB_PLAN: JSON.stringify(made.plan),
        TEST_WEB_RECORD: join(made.folder, "record.txt"),
        TEST_WEB_STARTS: join(made.folder, "starts.txt"),
        CUCUMBER_REPORTS_FOLDER: reportsOf(made),
      },
    },
  );
  made.answer = {
    status: result.status,
    said: `${result.stdout}${result.stderr}`,
  };
};

When("test-web is run", function (this: SpecWorld) {
  testWeb(this, []);
});

When("test-web is run with {string}", function (this: SpecWorld, told: string) {
  testWeb(this, told.split(" "));
});

const answer = (world: SpecWorld) => {
  const given = run(world).answer;
  assert.ok(given !== undefined, "test-web was not run.");
  return given;
};

const shardsRun = (world: SpecWorld): Shard[] =>
  readFileSync(join(run(world).folder, "record.txt"), "utf8")
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line) as Shard);

const shardOf = (world: SpecWorld, share: string): Shard => {
  const shard = shardsRun(world).find((one) => one.share === share);
  assert.ok(
    shard !== undefined,
    `No shard ${share} was run: ${answer(world).said}`,
  );
  return shard;
};

Then("test-web fails", function (this: SpecWorld) {
  assert.equal(answer(this).status, 1, answer(this).said);
});

Then("test-web passes", function (this: SpecWorld) {
  assert.equal(answer(this).status, 0, answer(this).said);
});

Then("test-web says {string}", function (this: SpecWorld, text: string) {
  const expected = placed(this, text);
  assert.ok(answer(this).said.includes(expected), answer(this).said);
});

Then(
  "the stand-in was run for {string}",
  function (this: SpecWorld, share: string) {
    shardOf(this, share);
  },
);

Then("the stand-in was not run", function (this: SpecWorld) {
  assert.deepEqual(shardsRun(this), []);
});

Then("every shard was started before any finished", function (this: SpecWorld) {
  const shards = shardsRun(this);
  const lastStarted = Math.max(...shards.map((shard) => shard.started));
  const firstFinished = Math.min(...shards.map((shard) => shard.finished));
  assert.ok(lastStarted <= firstFinished, JSON.stringify(shards));
});

Then(
  "shard {string} was told the reports folder {string}",
  function (this: SpecWorld, share: string, folder: string) {
    assert.equal(slashed(shardOf(this, share).reports), placed(this, folder));
  },
);

Then(
  "there was a shard for every two of the computer's cores, and no more than four",
  function (this: SpecWorld) {
    const count = Math.min(
      4,
      Math.max(1, Math.floor(availableParallelism() / 2)),
    );
    const shares = shardsRun(this)
      .map((shard) => shard.share)
      .sort();
    const expected = Array.from(
      { length: count },
      (_, at) => `${at + 1}/${count}`,
    ).sort();
    assert.deepEqual(shares, expected);
  },
);

const keptFailures = (world: SpecWorld): string => {
  const kept = join(reportsOf(run(world)), "web-failed.txt");
  assert.ok(existsSync(kept), "reports/web-failed.txt was not written.");
  return readFileSync(kept, "utf8");
};

Then(
  "reports\\/web-failed.txt names {string}",
  function (this: SpecWorld, line: string) {
    const kept = keptFailures(this);
    assert.ok(kept.split("\n").includes(line), kept);
  },
);

Then("reports\\/web-failed.txt names no scenario", function (this: SpecWorld) {
  assert.equal(keptFailures(this), "");
});

Then(
  "reports\\/route-hits holds what shard {string} kept",
  function (this: SpecWorld, share: string) {
    const name = `stand-in-${share.replace("/", "-of-")}.json`;
    const kept = readFileSync(
      join(shardOf(this, share).reports, "route-hits", name),
      "utf8",
    );
    const gathered = join(reportsOf(run(this)), "route-hits", name);
    assert.ok(existsSync(gathered), `${name} was not gathered.`);
    assert.equal(readFileSync(gathered, "utf8"), kept);
  },
);
