import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { WhatASetNewPasswordLinkIsWorth } from "../../../../../src/application/operations/accounts/WhatASetNewPasswordLinkIsWorth.js";
import type { SetNewPasswordLinkWorth } from "../../../../../src/application/operations/accounts/setNewPasswordLinks.js";
import { ReadOnlyDate } from "../../../../../src/domain/common/ReadOnlyDate.js";
import type { Registering } from "../../../../support/registering.js";
import type { SpecWorld } from "../../../../support/world.js";

const registeringOf = (world: SpecWorld): Registering => {
  assert.ok(world.registering !== undefined, "Registering is not stood up.");
  return world.registering;
};

const momentOf = (world: SpecWorld): ReadOnlyDate => {
  assert.ok(world.moment !== undefined, "No moment has been named.");
  return ReadOnlyDate.from(world.moment);
};

const linkInHand = (world: SpecWorld): string => {
  assert.ok(
    world.linkInHand !== undefined,
    "The scenario has hold of no link.",
  );
  return world.linkInHand;
};

// Every answer this scenario has had, in the order it had them, so that asking
// twice can be compared with itself. Kept apart from what asking about a
// confirmation link answered, since a scenario that asked both would otherwise
// compare one with the other.
const answers = new WeakMap<SpecWorld, SetNewPasswordLinkWorth[]>();

const answersTo = (world: SpecWorld): SetNewPasswordLinkWorth[] => {
  let found = answers.get(world);
  if (found === undefined) {
    found = [];
    answers.set(world, found);
  }
  return found;
};

const ask = async (world: SpecWorld): Promise<void> => {
  const worth = await registeringOf(world).worthOfSetNewPasswordLink(
    new WhatASetNewPasswordLinkIsWorth(linkInHand(world), momentOf(world)),
  );
  answersTo(world).push(worth);
};

Given(
  "what the link is worth for setting a password has been asked",
  async function (this: SpecWorld) {
    await ask(this);
  },
);

When(
  "what the link is worth for setting a password is asked",
  async function (this: SpecWorld) {
    await ask(this);
  },
);

Then(
  "the link is worth {string} for setting a password",
  function (this: SpecWorld, worth: string) {
    const had = answersTo(this);
    const last = had[had.length - 1];
    assert.ok(last !== undefined, "Nothing has been asked.");
    assert.equal(last, worth);
  },
);

Then(
  "both askings about setting a password answer the same",
  function (this: SpecWorld) {
    const had = answersTo(this);
    assert.equal(had.length, 2, `${had.length} answers came back.`);
    assert.equal(had[0], had[1]);
  },
);
