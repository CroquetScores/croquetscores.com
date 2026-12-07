import { strict as assert } from "node:assert";

import { Given, Then, When } from "@cucumber/cucumber";

import { TournamentFingerprints } from "../../../../../src/application/operations/tournaments/TournamentFingerprints.js";
import type { TournamentFingerprint } from "../../../../../src/application/operations/tournaments/tournamentsOfWebsite.js";
import type { SpecWorld } from "../../../../support/world.js";
import { inHandOf, scenarioOf } from "../aRequest.js";

// What was answered the time before the one the scenario is about, kept beside
// the world and not in it, since nothing else compares one answer with an
// earlier one.
const earlier = new WeakMap<SpecWorld, readonly TournamentFingerprint[]>();

// Asked with nobody signed in.
const ask = (
  world: SpecWorld,
  website: string,
): Promise<readonly TournamentFingerprint[]> =>
  inHandOf(world).ask(new TournamentFingerprints(website));

const answered = (world: SpecWorld): readonly TournamentFingerprint[] => {
  assert.ok(
    world.failure === undefined,
    `Asking was refused: ${String(world.failure)}`,
  );
  assert.ok(world.answer !== undefined, "The fingerprints were not asked for.");
  return world.answer as readonly TournamentFingerprint[];
};

const idOf = (world: SpecWorld, name: string): string => {
  const id = scenarioOf(world).byName.get(name);
  assert.ok(id !== undefined, `No tournament "${name}" was created.`);
  return id.value;
};

const fingerprintIn = (
  fingerprints: readonly TournamentFingerprint[],
  world: SpecWorld,
  name: string,
): string | undefined => {
  const id = idOf(world, name);
  return fingerprints.find((each) => each.id === id)?.fingerprint;
};

// Of croquetscores.com, as every asking is that names no website.
Given(
  "the fingerprints of the tournaments have been asked for",
  async function (this: SpecWorld) {
    earlier.set(this, await ask(this, "croquetscores.com"));
  },
);

const askedFor = async (world: SpecWorld, website: string): Promise<void> => {
  try {
    world.answer = await ask(world, website);
  } catch (failure) {
    world.failure = failure;
  }
};

When(
  "the fingerprints of the tournaments are asked for",
  async function (this: SpecWorld) {
    await askedFor(this, "croquetscores.com");
  },
);

When(
  "the fingerprints of the tournaments on {string} are asked for",
  async function (this: SpecWorld, website: string) {
    await askedFor(this, website);
  },
);

Then(
  "{string} is given a fingerprint",
  function (this: SpecWorld, name: string) {
    assert.notEqual(fingerprintIn(answered(this), this, name), undefined);
  },
);

Then(
  "{string} is not given a fingerprint",
  function (this: SpecWorld, name: string) {
    assert.equal(fingerprintIn(answered(this), this, name), undefined);
  },
);

Then(
  "{int} fingerprints are answered",
  function (this: SpecWorld, count: number) {
    assert.equal(answered(this).length, count);
  },
);

const beforeAndNow = (
  world: SpecWorld,
  name: string,
): { readonly before: string; readonly now: string } => {
  const asked = earlier.get(world);
  assert.ok(asked !== undefined, "The fingerprints were not asked for before.");
  const before = fingerprintIn(asked, world, name);
  const now = fingerprintIn(answered(world), world, name);
  assert.ok(before !== undefined, `"${name}" was not given one before.`);
  assert.ok(now !== undefined, `"${name}" is not given one now.`);
  return { before, now };
};

Then(
  "the fingerprint of {string} is as it was",
  function (this: SpecWorld, name: string) {
    const { before, now } = beforeAndNow(this, name);
    assert.equal(now, before);
  },
);

Then(
  "the fingerprint of {string} has changed",
  function (this: SpecWorld, name: string) {
    const { before, now } = beforeAndNow(this, name);
    assert.notEqual(now, before);
  },
);
