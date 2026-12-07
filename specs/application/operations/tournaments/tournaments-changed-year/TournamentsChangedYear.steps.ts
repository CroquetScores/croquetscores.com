import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import {
  TournamentsChangedYear,
  type TournamentYearChanged,
  type TournamentsChangedYearPage,
} from "../../../../../src/application/operations/tournaments/TournamentsChangedYear.js";
import type { SpecWorld } from "../../../../support/world.js";
import { inHandOf, tournamentNamed } from "../aRequest.js";
import { askingOf } from "../tournaments-for-apps/TournamentsForApps.steps.js";

// Asked with nobody signed in. What the scenario says of the moment and the
// size of a page is said in the steps of a year's tournaments, and so is what
// the page says besides its tournaments (TournamentsForApps.steps.ts), since
// the two are answered in the same terms. A tournament is answered by its id,
// so the steps here find it by the name the scenario created it with.

// The query is made inside the try, since it is the query that refuses a page
// or a size that cannot be asked, before it is sent.
const ask = async (
  world: SpecWorld,
  website: string,
  page: number,
): Promise<void> => {
  const asking = askingOf(world);
  // Each cleared first, so that what an earlier asking left is not read as
  // what this one did.
  world.answer = undefined;
  world.failure = undefined;
  try {
    world.answer = await inHandOf(world).ask(
      new TournamentsChangedYear(
        website,
        asking.changedSince,
        page,
        asking.pageSize,
      ),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

When(
  "the tournaments that changed year are asked for",
  async function (this: SpecWorld) {
    await ask(this, "croquetscores.com", 1);
  },
);

When(
  "the tournaments that changed year on {string} are asked for",
  async function (this: SpecWorld, website: string) {
    await ask(this, website, 1);
  },
);

// Any number is a page for this step, so that one that cannot be asked for
// can be asked for and refused.
When(
  "page {float} of the tournaments that changed year is asked for",
  async function (this: SpecWorld, page: number) {
    await ask(this, "croquetscores.com", page);
  },
);

const answered = (world: SpecWorld): readonly TournamentYearChanged[] => {
  const answer = world.answer as TournamentsChangedYearPage | undefined;
  assert.ok(
    answer !== undefined && "pageSize" in answer,
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return answer.tournaments;
};

const answeredAs = (world: SpecWorld, name: string): TournamentYearChanged => {
  const id = tournamentNamed(world, name).value;
  const them = answered(world).filter((each) => each.tournamentId === id);
  assert.equal(them.length, 1, `${String(them.length)} are ${name}.`);
  return them[0]!;
};

Then(
  "{string} is answered as having changed year",
  function (this: SpecWorld, name: string) {
    answeredAs(this, name);
  },
);

Then(
  "{string} is not answered as having changed year",
  function (this: SpecWorld, name: string) {
    const id = tournamentNamed(this, name).value;
    assert.ok(
      answered(this).every((each) => each.tournamentId !== id),
      `${name} is answered.`,
    );
  },
);

Then(
  /^(\d+) tournaments? (?:is|are) answered as having changed year$/,
  function (this: SpecWorld, count: string) {
    assert.equal(answered(this).length, Number(count));
  },
);

const ordinals = ["first", "second", "third"];

Then(
  /^the (first|second|third) tournament answered as having changed year is "([^"]*)"$/,
  function (this: SpecWorld, ordinal: string, name: string) {
    const tournament = answered(this)[ordinals.indexOf(ordinal)];
    assert.ok(tournament !== undefined, `No ${ordinal} is answered.`);
    assert.equal(tournament.tournamentId, tournamentNamed(this, name).value);
  },
);

Then(
  "{string} is answered as having been in {int} before",
  function (this: SpecWorld, name: string, year: number) {
    assert.equal(answeredAs(this, name).previousYear, year);
  },
);

Then(
  "{string} is answered as in {int} now",
  function (this: SpecWorld, name: string, year: number) {
    assert.equal(answeredAs(this, name).newYear, year);
  },
);

Then(
  "{string} is answered as having changed year at {string}",
  function (this: SpecWorld, name: string, moment: string) {
    assert.equal(
      answeredAs(this, name).changedAt.toDate().toISOString(),
      new Date(moment).toISOString(),
    );
  },
);
