import { After, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { availableParallelism, tmpdir } from "node:os";
import { join } from "node:path";

import type { SpecWorld } from "../../support/world.js";

// The real script, run from the root of the repository, given a list of the
// scenario's own targets in place of building them. Each target is a stand-in
// that records its name, the folder it was run in and when, says a line of its
// own, and fails where the scenario said it does. A stand-in that starts first
// in its shard waits until one has started in every shard, so that targets run
// side by side can be seen to whatever the machine's load. Its reports go to a
// folder of the scenario's, so that the repository's own are not written over;
// a path the feature says is under "reports" is under that folder.
interface Ran {
  readonly name: string;
  // What it was told after the stand-in's own words, as one line.
  readonly told: string;
  readonly folder: string;
  readonly started: number;
  readonly finished: number;
}

interface Run {
  readonly folder: string;
  readonly targets: { name: string; crate: string }[];
  readonly failing: Set<string>;
  answer?: { status: number | null; said: string };
}

const runs = new WeakMap<SpecWorld, Run>();

const STAND_IN = `
import { appendFileSync, readFileSync } from "node:fs";
const [name, failing, shards, ...told] = process.argv.slice(2);
const started = Date.now();
appendFileSync(process.env.TEST_WITHOUT_WEB_STARTS, name + "\\n");
const startedSoFar = () => readFileSync(process.env.TEST_WITHOUT_WEB_STARTS, "utf8").split("\\n").filter(Boolean).length;
// Targets run one after another never all start, so it gives up after a while
// rather than waiting for ever, and the scenario that asks says so.
while (startedSoFar() < Number(shards) && Date.now() - started < 10000) {
  await new Promise((done) => setTimeout(done, 20));
}
console.log("the stand-in for " + name + " said this");
appendFileSync(process.env.TEST_WITHOUT_WEB_RECORD, JSON.stringify({ name, told: told.join(" "), folder: process.cwd(), started, finished: Date.now() }) + "\\n");
process.exit(failing === "fails" ? 1 : 0);
`;

const run = (world: SpecWorld): Run => {
  let made = runs.get(world);
  if (made === undefined) {
    const folder = mkdtempSync(join(tmpdir(), "test-without-web-"));
    writeFileSync(join(folder, "stand-in.mjs"), STAND_IN);
    writeFileSync(join(folder, "record.txt"), "");
    writeFileSync(join(folder, "starts.txt"), "");
    made = { folder, targets: [], failing: new Set() };
    runs.set(world, made);
  }
  return made;
};

After(function (this: SpecWorld) {
  const made = runs.get(this);
  if (made !== undefined) rmSync(made.folder, { recursive: true, force: true });
});

const reportsOf = (made: Run): string => join(made.folder, "reports");

// Each crate's folder, a folder of the scenario's named for it.
const crateFolder = (made: Run, crate: string): string =>
  join(made.folder, "crates", crate);

Given(
  "the targets {string}, {string}, {string} and {string} of the crate {string}",
  function (
    this: SpecWorld,
    first: string,
    second: string,
    third: string,
    fourth: string,
    crate: string,
  ) {
    const made = run(this);
    mkdirSync(crateFolder(made, crate), { recursive: true });
    for (const name of [first, second, third, fourth]) {
      made.targets.push({ name, crate });
    }
  },
);

Given(
  "the target {string} of the crate {string}",
  function (this: SpecWorld, name: string, crate: string) {
    const made = run(this);
    mkdirSync(crateFolder(made, crate), { recursive: true });
    made.targets.push({ name, crate });
  },
);

Given("{string} fails", function (this: SpecWorld, name: string) {
  run(this).failing.add(name);
});

const testWithoutWeb = (world: SpecWorld, told: string[]): void => {
  const made = run(world);
  // How many shards the script will have, so that each stand-in knows how
  // many to wait for: what it was told, or the default.
  const shardsAt = told.indexOf("--shards");
  const shards =
    shardsAt === -1
      ? Math.min(4, Math.max(1, Math.floor(availableParallelism() / 2)))
      : Number(told[shardsAt + 1]);
  const list = join(made.folder, "targets.json");
  writeFileSync(
    list,
    JSON.stringify(
      made.targets.map(({ name, crate }) => ({
        name,
        crate,
        folder: crateFolder(made, crate),
        command: [
          process.execPath,
          join(made.folder, "stand-in.mjs"),
          name,
          made.failing.has(name) ? "fails" : "passes",
          String(Math.min(shards, made.targets.length)),
        ],
      })),
    ),
  );
  const result = spawnSync(
    process.execPath,
    ["scripts/test/test-without-web.mjs", ...told],
    {
      encoding: "utf8",
      env: {
        ...process.env,
        TEST_WITHOUT_WEB_TARGETS: list,
        TEST_WITHOUT_WEB_RECORD: join(made.folder, "record.txt"),
        TEST_WITHOUT_WEB_STARTS: join(made.folder, "starts.txt"),
        CUCUMBER_REPORTS_FOLDER: reportsOf(made),
      },
    },
  );
  made.answer = {
    status: result.status,
    said: `${result.stdout}${result.stderr}`,
  };
};

When("test-without-web is run", function (this: SpecWorld) {
  testWithoutWeb(this, []);
});

When(
  "test-without-web is run with {string}",
  function (this: SpecWorld, told: string) {
    testWithoutWeb(this, told.split(" "));
  },
);

const answer = (world: SpecWorld) => {
  const given = run(world).answer;
  assert.ok(given !== undefined, "test-without-web was not run.");
  return given;
};

const ranTargets = (world: SpecWorld): Ran[] =>
  readFileSync(join(run(world).folder, "record.txt"), "utf8")
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line) as Ran);

const ranAs = (world: SpecWorld, name: string): Ran[] =>
  ranTargets(world).filter((ran) => ran.name === name);

const ranOnce = (world: SpecWorld, name: string): Ran => {
  const times = ranAs(world, name);
  assert.equal(times.length, 1, answer(world).said);
  return times[0] as Ran;
};

Then("test-without-web fails", function (this: SpecWorld) {
  assert.equal(answer(this).status, 1, answer(this).said);
});

Then("test-without-web passes", function (this: SpecWorld) {
  assert.equal(answer(this).status, 0, answer(this).said);
});

Then(
  "test-without-web says {string}",
  function (this: SpecWorld, text: string) {
    assert.ok(answer(this).said.includes(text), answer(this).said);
  },
);

Then("{string} was run once", function (this: SpecWorld, name: string) {
  ranOnce(this, name);
});

Then(
  "{string} was run told {string}",
  function (this: SpecWorld, name: string, told: string) {
    assert.ok(
      ranTargets(this).some((ran) => ran.name === name && ran.told === told),
      JSON.stringify(ranTargets(this)),
    );
  },
);

Then("no target was run", function (this: SpecWorld) {
  assert.deepEqual(ranTargets(this), []);
});

Then(
  "{string} and {string} were run side by side",
  function (this: SpecWorld, one: string, other: string) {
    const first = ranOnce(this, one);
    const second = ranOnce(this, other);
    assert.ok(
      first.started <= second.finished && second.started <= first.finished,
      JSON.stringify([first, second]),
    );
  },
);

Then(
  "{string} was run before {string}",
  function (this: SpecWorld, one: string, other: string) {
    assert.ok(
      ranOnce(this, one).finished <= ranOnce(this, other).started,
      JSON.stringify(ranTargets(this)),
    );
  },
);

Then(
  "{string} was run in the folder of the crate {string}",
  function (this: SpecWorld, name: string, crate: string) {
    assert.equal(ranOnce(this, name).folder, crateFolder(run(this), crate));
  },
);

Then(
  "{string} holds what {string} said",
  function (this: SpecWorld, path: string, name: string) {
    const file = join(reportsOf(run(this)), path.replace(/^reports\//, ""));
    assert.ok(existsSync(file), `${path} was not written.`);
    const text = readFileSync(file, "utf8");
    assert.ok(text.includes(`the stand-in for ${name} said this`), text);
  },
);

const keptFailures = (world: SpecWorld): string => {
  const kept = join(reportsOf(run(world)), "without-web-failed.txt");
  assert.ok(
    existsSync(kept),
    "reports/without-web-failed.txt was not written.",
  );
  return readFileSync(kept, "utf8");
};

Then(
  "reports\\/without-web-failed.txt names {string}",
  function (this: SpecWorld, line: string) {
    const kept = keptFailures(this);
    assert.ok(kept.split("\n").includes(line), kept);
  },
);

Then(
  "reports\\/without-web-failed.txt names no target",
  function (this: SpecWorld) {
    assert.equal(keptFailures(this), "");
  },
);

Then(
  "there were as many shards as test-web would have",
  function (this: SpecWorld) {
    const expected = Math.min(
      4,
      Math.max(1, Math.floor(availableParallelism() / 2)),
    );
    const folders = readdirSync(
      join(reportsOf(run(this)), "without-web-shards"),
    );
    assert.equal(folders.length, expected, folders.join(", "));
  },
);
