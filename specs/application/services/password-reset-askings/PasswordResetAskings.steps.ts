import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { PasswordResetAskings } from "../../../../src/application/services/PasswordResetAskings.js";
import { ReadOnlyDate } from "../../../../src/domain/common/ReadOnlyDate.js";
import type { SpecWorld } from "../../../support/world.js";

// What stands behind "a record of password reset askings" is decided by the
// steps of whatever implements it (specs/infrastructure/support/), since this
// feature is written for any record and these steps may name none.
const recordOf = (world: SpecWorld): PasswordResetAskings => {
  assert.ok(
    world.passwordResetAskings !== undefined,
    "There is no record of password reset askings.",
  );
  return world.passwordResetAskings;
};

const momentOf = (world: SpecWorld): ReadOnlyDate => {
  assert.ok(world.moment !== undefined, "No moment has been named.");
  return ReadOnlyDate.from(world.moment);
};

// The most a scenario lets through an hour, which the caller gives with every
// asking rather than the record keeping it.
const most = new WeakMap<SpecWorld, number>();

const mostOf = (world: SpecWorld): number => {
  const given = most.get(world);
  assert.ok(given !== undefined, "No most has been given.");
  return given;
};

// Asked as a request being served asks: whatever an asking needs around it is
// whatever put the record there, and the steps ask for it the same way
// wherever they run.
const ask = async (
  world: SpecWorld,
  ipAddress: string,
  at: ReadOnlyDate,
): Promise<boolean> => {
  const letThrough = await world.asARequest(() =>
    recordOf(world).ask(ipAddress, at, mostOf(world)),
  );
  world.askingsAnswered.push(letThrough);
  return letThrough;
};

Given(
  "at most {int} askings an hour",
  function (this: SpecWorld, atMost: number) {
    most.set(this, atMost);
  },
);

// What has happened already ------------------------------------------------------

// Each says what it was answered as well as when it was asked, so that a
// scenario that sets itself up wrongly fails where it does rather than at the
// asking it is about.
Given(
  "{string} was let through at {string}",
  async function (this: SpecWorld, ipAddress: string, moment: string) {
    const letThrough = await ask(
      this,
      ipAddress,
      ReadOnlyDate.from(new Date(moment)),
    );
    assert.equal(letThrough, true, `${ipAddress} was held at ${moment}.`);
  },
);

Given(
  "{string} was held at {string}",
  async function (this: SpecWorld, ipAddress: string, moment: string) {
    const letThrough = await ask(
      this,
      ipAddress,
      ReadOnlyDate.from(new Date(moment)),
    );
    assert.equal(
      letThrough,
      false,
      `${ipAddress} was let through at ${moment}.`,
    );
  },
);

// Asking --------------------------------------------------------------------------

When("{string} asks", async function (this: SpecWorld, ipAddress: string) {
  await ask(this, ipAddress, momentOf(this));
});

// Both at once, each as its own request, so that they race rather than one
// waiting for the other to be done with.
When(
  "{string} asks twice at once",
  async function (this: SpecWorld, ipAddress: string) {
    const at = momentOf(this);
    await Promise.all([ask(this, ipAddress, at), ask(this, ipAddress, at)]);
  },
);

// What asking answered ---------------------------------------------------------------

// The last asking the scenario made, which is the one it is asking about.
const lastAnswer = (world: SpecWorld): boolean => {
  const letThrough = world.askingsAnswered.at(-1);
  assert.ok(letThrough !== undefined, "Nothing has been asked.");
  return letThrough;
};

Then("the asking is let through", function (this: SpecWorld) {
  assert.equal(lastAnswer(this), true, "It was held.");
});

Then("the asking is held", function (this: SpecWorld) {
  assert.equal(lastAnswer(this), false, "It was let through.");
});

Then("one of the two askings was held", function (this: SpecWorld) {
  const both = this.askingsAnswered.slice(-2);
  assert.equal(both.length, 2, "Two askings were not made.");
  assert.deepEqual(
    both.filter((letThrough) => !letThrough),
    [false],
    "Both askings were answered the same.",
  );
});
