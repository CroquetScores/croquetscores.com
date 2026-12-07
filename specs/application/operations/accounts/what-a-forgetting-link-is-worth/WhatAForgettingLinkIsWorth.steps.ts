import { Given, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { WhatAForgettingLinkIsWorth } from "../../../../../src/application/operations/accounts/WhatAForgettingLinkIsWorth.js";
import { ReadOnlyDate } from "../../../../../src/domain/common/ReadOnlyDate.js";
import type { Registering } from "../../../../support/registering.js";
import type { SpecWorld } from "../../../../support/world.js";
import { answersTo } from "../what-a-confirmation-link-is-worth/WhatAConfirmationLinkIsWorth.steps.js";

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

// The reader is signed in to the account the scenario names, and what the
// query carries is the account they are signed in to.
const signedInTo = async (
  world: SpecWorld,
  address: string,
): Promise<string> => {
  const account = await registeringOf(world).accountFor(address);
  assert.ok(account !== undefined, `There is no account for ${address}.`);
  return account.id.value;
};

const heldBy = (world: SpecWorld): string => {
  assert.ok(world.accountHeld !== undefined, "The scenario holds no account.");
  return world.accountHeld;
};

// An answer goes into the list asking what a link to confirm an address is
// worth answers into, so that "the link is worth" and "both askings answer the
// same" read either. A refusal is kept rather than thrown, since one scenario
// is about how the asking is refused. Only the asking is caught, so that a
// scenario missing its link or its moment says so rather than reading as a
// refusal.
const askAs = async (world: SpecWorld, reader: string): Promise<void> => {
  const registering = registeringOf(world);
  const query = new WhatAForgettingLinkIsWorth(
    linkInHand(world),
    reader,
    momentOf(world),
  );
  world.failure = undefined;
  try {
    answersTo(world).push(await registering.worthOfForgettingLink(query));
  } catch (failure) {
    world.failure = failure;
  }
};

When(
  "the reader signed in to the account for {string} asks what that link is worth",
  async function (this: SpecWorld, address: string) {
    await askAs(this, await signedInTo(this, address));
  },
);

Given(
  "the reader signed in to the account for {string} has asked what that link is worth",
  async function (this: SpecWorld, address: string) {
    await askAs(this, await signedInTo(this, address));
    assert.equal(this.failure, undefined, "Asking was refused.");
  },
);

When(
  "the reader signed in to that account asks what that link is worth",
  async function (this: SpecWorld) {
    await askAs(this, heldBy(this));
  },
);

When(
  "the reader signed in to the account written as {string} asks what that link is worth",
  async function (this: SpecWorld, reader: string) {
    await askAs(this, reader);
  },
);

// What the link carries changed and its signature left as it was, as a reader
// editing a link they were sent would leave it.
Given("that link is altered", function (this: SpecWorld) {
  this.linkInHand = registeringOf(this).altered(linkInHand(this));
});
