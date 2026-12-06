import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import { AddressesOfWebsite } from "../../../../../src/application/operations/tournaments/AddressesOfWebsite.js";
import type { SpecWorld } from "../../../../support/world.js";
import { inHandOf } from "../aRequest.js";

const addressesAnswered = (world: SpecWorld): readonly string[] => {
  assert.ok(
    Array.isArray(world.answer),
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return world.answer as readonly string[];
};

// Asked with nobody signed in, as a sitemap is read by anybody.
const ask = async (world: SpecWorld, website: string): Promise<void> => {
  try {
    world.answer = await inHandOf(world).ask(new AddressesOfWebsite(website));
  } catch (failure) {
    world.failure = failure;
  }
};

When(
  "the addresses of the tournaments are asked for",
  async function (this: SpecWorld) {
    await ask(this, "croquetscores.com");
  },
);

When(
  "the addresses of the tournaments on {string} are asked for",
  async function (this: SpecWorld, website: string) {
    await ask(this, website);
  },
);

Then(
  "the address {string} is answered",
  function (this: SpecWorld, address: string) {
    assert.ok(addressesAnswered(this).includes(address), `${address} is not.`);
  },
);

Then(
  "the address {string} is not answered",
  function (this: SpecWorld, address: string) {
    assert.ok(!addressesAnswered(this).includes(address), `${address} is.`);
  },
);

Then(
  /^the (first|second) address answered is "(.*)"$/,
  function (this: SpecWorld, which: string, address: string) {
    const place = ["first", "second"].indexOf(which);
    assert.equal(addressesAnswered(this)[place], address);
  },
);

Then(
  /^(\d+) address(?:es)? (?:is|are) answered$/,
  function (this: SpecWorld, count: string) {
    assert.equal(addressesAnswered(this).length, Number(count));
  },
);

Then("no address is answered", function (this: SpecWorld) {
  assert.deepEqual(addressesAnswered(this), []);
});
