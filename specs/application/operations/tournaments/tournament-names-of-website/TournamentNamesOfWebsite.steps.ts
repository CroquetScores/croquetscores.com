import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import { TournamentNamesOfWebsite } from "../../../../../src/application/operations/tournaments/TournamentNamesOfWebsite.js";
import type { SpecWorld } from "../../../../support/world.js";
import { inHandOf } from "../aRequest.js";

// The names answered, once asking was not refused: a step reading them from a
// refused request would say there are none when the truth is that nobody was
// told.
const namesAnswered = (world: SpecWorld): readonly string[] => {
  assert.ok(
    Array.isArray(world.answer),
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return world.answer as readonly string[];
};

// Asked with nobody signed in.
const ask = async (world: SpecWorld, website: string): Promise<void> => {
  try {
    world.answer = await inHandOf(world).ask(
      new TournamentNamesOfWebsite(website),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

When(
  "the names of the tournaments are asked for",
  async function (this: SpecWorld) {
    await ask(this, "croquetscores.com");
  },
);

When(
  "the names of the tournaments on {string} are asked for",
  async function (this: SpecWorld, website: string) {
    await ask(this, website);
  },
);

Then("the name {string} is answered", function (this: SpecWorld, name: string) {
  assert.ok(
    namesAnswered(this).includes(name),
    `The names answered are ${inspect(namesAnswered(this))}.`,
  );
});

Then(
  "the name {string} is not answered",
  function (this: SpecWorld, name: string) {
    assert.ok(
      !namesAnswered(this).includes(name),
      `The names answered are ${inspect(namesAnswered(this))}.`,
    );
  },
);

Then(
  /^the (first|second|third) name answered is "(.*)"$/,
  function (this: SpecWorld, which: string, name: string) {
    const place = ["first", "second", "third"].indexOf(which);
    assert.equal(namesAnswered(this)[place], name);
  },
);

Then(
  /^(\d+) names? (?:is|are) answered$/,
  function (this: SpecWorld, count: string) {
    assert.equal(namesAnswered(this).length, Number(count));
  },
);

Then("no name is answered", function (this: SpecWorld) {
  assert.deepEqual(namesAnswered(this), []);
});
