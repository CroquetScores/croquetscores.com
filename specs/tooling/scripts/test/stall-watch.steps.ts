import { After, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { EventEmitter } from "node:events";
import { mock } from "node:test";

import {
  stallMinutes,
  startMinutes,
} from "../../../../scripts/test/stall-limit.mjs";
import type { SpecWorld } from "../../support/world.js";

// The real formatter and the real limits, with the clock and the timers made
// to move when a step says so, since a scenario that waited ten minutes for a
// run to stall would be the stall it describes. Its state is kept here and not
// in the shared world, since no other feature has a use for it.
interface Watch {
  readonly broadcaster: EventEmitter;
  readonly said: string[];
  readonly exits: number[];
  readonly started: Map<string, string>;
  next: number;
}

const watches = new WeakMap<SpecWorld, Watch>();

// What the settings were before a scenario changed them, so that the one after
// it is not given what this one left behind. Only one scenario runs in a
// worker at a time.
const settings = ["CUCUMBER_STALL_MINUTES", "CUCUMBER_START_STALL_MINUTES"];
const before = new Map<string, string | undefined>();

const set = (name: string, value: string | undefined): void => {
  if (!before.has(name)) before.set(name, process.env[name]);
  if (value === undefined) delete process.env[name];
  else process.env[name] = value;
};

After(function () {
  mock.timers.reset();
  mock.restoreAll();
  for (const [name, value] of before) {
    if (value === undefined) delete process.env[name];
    else process.env[name] = value;
  }
  before.clear();
});

const watch = (world: SpecWorld): Watch => {
  const begun = watches.get(world);
  assert.ok(begun !== undefined, "No run has begun.");
  return begun;
};

const minute = 60_000;

Given("no limit is set", function () {
  for (const name of settings) set(name, undefined);
});

Given("the time to begin is {int} minutes", function (minutes: number) {
  set("CUCUMBER_START_STALL_MINUTES", String(minutes));
});

Given(
  "the time between scenarios is {int} minutes",
  function (minutes: number) {
    set("CUCUMBER_STALL_MINUTES", String(minutes));
  },
);

Given(
  "the setting {string} is {string}",
  function (name: string, written: string) {
    set(name, written);
  },
);

Given("a run has begun", async function (this: SpecWorld) {
  mock.timers.enable({ apis: ["setInterval", "Date"], now: 0 });
  const said: string[] = [];
  const exits: number[] = [];
  mock.method(console, "error", (text: string) => said.push(text));
  // The real one ends the process, which a scenario cannot be allowed to do.
  mock.method(process, "exit", (code: number) => exits.push(code));
  // Imported now and not at the top, so that the limits are read when the run
  // begins, as they are for a real run.
  const { default: StallWatch } =
    await import("../../../../scripts/test/stall-watch.mjs");
  const broadcaster = new EventEmitter();
  new StallWatch({
    eventBroadcaster: broadcaster,
    parsedArgvOptions: {},
  });
  watches.set(this, { broadcaster, said, exits, started: new Map(), next: 0 });
});

const startedScenarios = (world: SpecWorld) => watch(world).started;

When("the scenario {string} starts", function (this: SpecWorld, name: string) {
  const { broadcaster, started } = watch(this);
  const n = watch(this).next++;
  broadcaster.emit("envelope", { pickle: { id: `p${n}`, name, uri: "x" } });
  broadcaster.emit("envelope", {
    testCase: { id: `c${n}`, pickleId: `p${n}` },
  });
  broadcaster.emit("envelope", {
    testCaseStarted: { id: `s${n}`, testCaseId: `c${n}` },
  });
  started.set(name, `s${n}`);
});

When(
  "the scenario {string} finishes",
  function (this: SpecWorld, name: string) {
    const id = startedScenarios(this).get(name);
    assert.ok(id !== undefined, `${name} was not started.`);
    watch(this).broadcaster.emit("envelope", {
      testCaseFinished: { testCaseStartedId: id },
    });
  },
);

When("the run finishes", function (this: SpecWorld) {
  watch(this).broadcaster.emit("envelope", { testRunFinished: {} });
});

const pass = (minutes: number): void => {
  mock.timers.tick(minutes * minute);
};

When("{int} minutes pass", function (minutes: number) {
  pass(minutes);
});

When("an hour passes", function () {
  pass(60);
});

When("the time to begin passes", function () {
  pass(startMinutes());
});

When("the time between scenarios passes", function () {
  pass(stallMinutes());
});

Then("the run is stopped", function (this: SpecWorld) {
  assert.ok(watch(this).exits.length > 0, "The run was not stopped.");
});

Then("the run is not stopped", function (this: SpecWorld) {
  assert.deepEqual(watch(this).exits, [], watch(this).said.join("\n"));
});

Then("the run fails", function (this: SpecWorld) {
  assert.equal(watch(this).exits[0], 1);
});

const said = (world: SpecWorld): string => watch(world).said.join("\n");

Then("the watch says {string}", function (this: SpecWorld, text: string) {
  assert.ok(said(this).includes(text), said(this));
});

Then(
  "the watch does not say {string}",
  function (this: SpecWorld, text: string) {
    assert.ok(!said(this).includes(text), said(this));
  },
);

// What the limits came to, read the way the run reads them.
const asked = new WeakMap<SpecWorld, { begin: number; between: number }>();

When("the limits are asked for", function (this: SpecWorld) {
  asked.set(this, { begin: startMinutes(), between: stallMinutes() });
});

Then(
  "the time to begin is read as {int} minutes",
  function (this: SpecWorld, minutes: number) {
    assert.equal(asked.get(this)?.begin, minutes);
  },
);

Then(
  "the time between scenarios is read as {int} minutes",
  function (this: SpecWorld, minutes: number) {
    assert.equal(asked.get(this)?.between, minutes);
  },
);
