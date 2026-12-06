import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import { CompetitionNamesOfWebsite } from "../../../../../src/application/operations/tournaments/CompetitionNamesOfWebsite.js";
import type { TournamentId } from "../../../../../src/domain/aggregates/tournaments/primitives/TournamentId.js";
import type { SpecWorld } from "../../../../support/world.js";
import {
  inHandOf,
  noTournament,
  scenarioOf,
  tournamentNamed,
} from "../aRequest.js";

const namesAnswered = (world: SpecWorld): readonly string[] => {
  assert.ok(
    Array.isArray(world.answer),
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return world.answer as readonly string[];
};

// Asked with nobody signed in, as the names are of the website's public pages,
// of the website the request came to.
const ask = async (
  world: SpecWorld,
  tournament: TournamentId,
): Promise<void> => {
  const website = scenarioOf(world).website ?? "croquetscores.com";
  try {
    world.answer = await inHandOf(world).ask(
      new CompetitionNamesOfWebsite(website, tournament.value),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

When(
  "the names of competitions are asked for, to name one in {string}",
  async function (this: SpecWorld, name: string) {
    await ask(this, tournamentNamed(this, name));
  },
);

When(
  "the names of competitions are asked for, to name one in a tournament there is not",
  async function (this: SpecWorld) {
    await ask(this, noTournament());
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
  /^the (first|second|third) name answered is "([^"]*)"$/,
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
