import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import type { TournamentChanged } from "../../../../../src/application/operations/tournaments/tournamentsOfWebsite.js";
import {
  TournamentsForApps,
  type TournamentsForAppsPage,
} from "../../../../../src/application/operations/tournaments/TournamentsForApps.js";
import { ReadOnlyDate } from "../../../../../src/domain/common/ReadOnlyDate.js";
import type { SpecWorld } from "../../../../support/world.js";
import { inHandOf } from "../aRequest.js";

// Asked with nobody signed in, narrowed to the sport of the filter the
// scenario chose, since that is the one thing of it an app can narrow by. The
// tournaments on the page are said in the words every list of a website's
// tournaments shares (tournamentsOfWebsite.steps.ts); what the page says
// besides them is said here.

export interface Asking {
  changedSince: ReadOnlyDate | undefined;
  // A page of 100 where the scenario says nothing, as the feature says, and
  // not the handler's most: the feature is what the scenarios are held to.
  pageSize: number;
}

const askings = new WeakMap<SpecWorld, Asking>();

// The tournaments that changed year are asked in the same terms, so their
// steps read what the scenario said here (TournamentsChangedYear.steps.ts).
export const askingOf = (world: SpecWorld): Asking => {
  let asking = askings.get(world);
  if (asking === undefined) {
    asking = { changedSince: undefined, pageSize: 100 };
    askings.set(world, asking);
  }
  return asking;
};

// The query is made inside the try, since it is the query that refuses a year,
// a page or a size that cannot be asked, before it is sent.
const ask = async (
  world: SpecWorld,
  website: string,
  year: number,
  page: number,
): Promise<void> => {
  const asking = askingOf(world);
  // Each cleared first, so that what an earlier asking left is not read as
  // what this one did.
  world.answer = undefined;
  world.failure = undefined;
  try {
    world.answer = await inHandOf(world).ask(
      new TournamentsForApps(
        website,
        year,
        world.filterChosen.sport,
        asking.changedSince,
        page,
        asking.pageSize,
      ),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

Given(
  "only the tournaments changed since {string} are to be asked for",
  function (this: SpecWorld, moment: string) {
    askingOf(this).changedSince = ReadOnlyDate.from(new Date(moment));
  },
);

// Any number is a size for this step, so that one that cannot be asked for
// can be asked for and refused.
Given(
  /^pages of (-?[\d.]+) tournaments? are to be asked for$/,
  function (this: SpecWorld, size: string) {
    askingOf(this).pageSize = Number(size);
  },
);

// Any number is a year for these steps, and a page, so that one that cannot
// be asked for can be asked for and refused.
When(
  "the tournaments for apps in {float} are asked for",
  async function (this: SpecWorld, year: number) {
    await ask(this, "croquetscores.com", year, 1);
  },
);

When(
  "the tournaments for apps on {string} in {float} are asked for",
  async function (this: SpecWorld, website: string, year: number) {
    await ask(this, website, year, 1);
  },
);

When(
  "page {float} of the tournaments for apps in {float} is asked for",
  async function (this: SpecWorld, page: number, year: number) {
    await ask(this, "croquetscores.com", year, page);
  },
);

const pageAnswered = (world: SpecWorld): TournamentsForAppsPage => {
  const answer = world.answer as TournamentsForAppsPage | undefined;
  assert.ok(
    answer !== undefined && "pageSize" in answer,
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return answer;
};

const answeredCalled = (world: SpecWorld, name: string): TournamentChanged => {
  const called = pageAnswered(world).tournaments.filter(
    (each) => each.name === name,
  );
  assert.equal(
    called.length,
    1,
    `${String(called.length)} are called ${name}.`,
  );
  return called[0]!;
};

Then(
  "{string} is answered as last changed at {string}",
  function (this: SpecWorld, name: string, moment: string) {
    assert.equal(
      answeredCalled(this, name).changedAt.toDate().toISOString(),
      new Date(moment).toISOString(),
    );
  },
);

Then("the total answered is {int}", function (this: SpecWorld, total: number) {
  assert.equal(pageAnswered(this).total, total);
});

Then("the page answered is {int}", function (this: SpecWorld, page: number) {
  assert.equal(pageAnswered(this).page, page);
});

Then(
  "the page size answered is {int}",
  function (this: SpecWorld, size: number) {
    assert.equal(pageAnswered(this).pageSize, size);
  },
);

Then(
  "the next page answered is {int}",
  function (this: SpecWorld, page: number) {
    assert.equal(pageAnswered(this).next, page);
  },
);

Then("no next page is answered", function (this: SpecWorld) {
  assert.equal(pageAnswered(this).next, undefined);
});

Then(
  "the list is answered as last changed at {string}",
  function (this: SpecWorld, moment: string) {
    assert.equal(
      pageAnswered(this).changedAt?.toDate().toISOString(),
      new Date(moment).toISOString(),
    );
  },
);

Then("the list is answered as never changed", function (this: SpecWorld) {
  assert.equal(pageAnswered(this).changedAt, undefined);
});
