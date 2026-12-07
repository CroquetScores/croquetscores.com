import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import {
  TournamentsArchived,
  type TournamentArchived,
  type TournamentsArchivedPage,
} from "../../../../../src/application/operations/tournaments/TournamentsArchived.js";
import { ReadOnlyDate } from "../../../../../src/domain/common/ReadOnlyDate.js";
import type { SpecWorld } from "../../../../support/world.js";
import { inHandOf, tournamentNamed } from "../aRequest.js";

// Asked with nobody signed in. What the page says besides its tournaments is
// said in the words of a year's tournaments for an app
// (TournamentsForApps.steps.ts), which read the same answer, so only the
// tournaments on it and how to ask are said here. A tournament is answered by
// its id, and is found by the name the scenario gave it.

interface Asking {
  archivedSince: ReadOnlyDate | undefined;
  // A page of 100 where the scenario says nothing, as the feature says, and
  // not the handler's most: the feature is what the scenarios are held to.
  pageSize: number;
}

const askings = new WeakMap<SpecWorld, Asking>();

const askingOf = (world: SpecWorld): Asking => {
  let asking = askings.get(world);
  if (asking === undefined) {
    asking = { archivedSince: undefined, pageSize: 100 };
    askings.set(world, asking);
  }
  return asking;
};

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
      new TournamentsArchived(
        website,
        asking.archivedSince,
        page,
        asking.pageSize,
      ),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

Given(
  "only the tournaments archived since {string} are to be asked for",
  function (this: SpecWorld, moment: string) {
    askingOf(this).archivedSince = ReadOnlyDate.from(new Date(moment));
  },
);

// Any number is a size for this step, so that one that cannot be asked for
// can be asked for and refused.
Given(
  /^pages of (-?[\d.]+) archived tournaments? are to be asked for$/,
  function (this: SpecWorld, size: string) {
    askingOf(this).pageSize = Number(size);
  },
);

When(
  "the archived tournaments are asked for",
  async function (this: SpecWorld) {
    await ask(this, "croquetscores.com", 1);
  },
);

When(
  "the archived tournaments on {string} are asked for",
  async function (this: SpecWorld, website: string) {
    await ask(this, website, 1);
  },
);

// Any number is a page for this step, so that one that cannot be asked for
// can be asked for and refused.
When(
  "page {float} of the archived tournaments is asked for",
  async function (this: SpecWorld, page: number) {
    await ask(this, "croquetscores.com", page);
  },
);

const archivedAnswered = (world: SpecWorld): readonly TournamentArchived[] => {
  const answer = world.answer as TournamentsArchivedPage | undefined;
  assert.ok(
    answer !== undefined && "pageSize" in answer,
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return answer.tournaments;
};

const archivedCalled = (
  world: SpecWorld,
  name: string,
): readonly TournamentArchived[] => {
  const id = tournamentNamed(world, name).value;
  return archivedAnswered(world).filter((each) => each.tournamentId === id);
};

Then(
  "{string} is answered as archived",
  function (this: SpecWorld, name: string) {
    assert.equal(archivedCalled(this, name).length, 1);
  },
);

Then(
  "{string} is not answered as archived",
  function (this: SpecWorld, name: string) {
    assert.equal(archivedCalled(this, name).length, 0);
  },
);

Then(
  "{string} is answered as archived at {string}",
  function (this: SpecWorld, name: string, moment: string) {
    const called = archivedCalled(this, name);
    assert.equal(called.length, 1, `${name} is not answered.`);
    assert.equal(
      called[0]!.archivedAt.toISOString(),
      new Date(moment).toISOString(),
    );
  },
);

Then(
  /^the (first|second) archived tournament answered is "(.*)"$/,
  function (this: SpecWorld, which: string, name: string) {
    const answered = archivedAnswered(this)[which === "first" ? 0 : 1];
    assert.equal(answered?.tournamentId, tournamentNamed(this, name).value);
  },
);

Then(
  /^(\d+) archived tournaments? (?:is|are) answered$/,
  function (this: SpecWorld, count: string) {
    assert.equal(archivedAnswered(this).length, Number(count));
  },
);
