// Asking for a sport's world ranking players for an app
// (WorldRankingPlayersForApps.feature), through the mediator "the
// application's world ranking players for apps" stands up, with nobody signed
// in. What the page says besides its players, how many in all, the page, its
// size, the next and when the list last changed, is said in the words a year's
// tournaments for an app says it in (TournamentsForApps.steps.ts), whose page
// holds the same of them under the same names.
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import {
  WorldRankingPlayersForApps,
  type WorldRankingPlayersForAppsPage,
} from "../../../../../src/application/operations/world-rankings/WorldRankingPlayersForApps.js";
import type { KeptWorldRankingPlayer } from "../../../../../src/application/services/WorldRankingPlayers.js";
import { ReadOnlyDate } from "../../../../../src/domain/common/ReadOnlyDate.js";
import type { SpecWorld } from "../../../../support/world.js";
import { keepingWhatCameOf } from "../../accounts/roleRequests.js";

interface Asking {
  changedSince: ReadOnlyDate | undefined;
  // A page of 100 where the scenario says nothing, as the feature says, and
  // not the handler's most: the feature is what the scenarios are held to.
  pageSize: number;
}

const askings = new WeakMap<SpecWorld, Asking>();

const askingOf = (world: SpecWorld): Asking => {
  let asking = askings.get(world);
  if (asking === undefined) {
    asking = { changedSince: undefined, pageSize: 100 };
    askings.set(world, asking);
  }
  return asking;
};

// The query is made inside what keeps the outcome, since it is the query that
// refuses a page or a size that cannot be asked, before it is sent.
const ask = async (
  world: SpecWorld,
  sport: string,
  page: number,
): Promise<void> => {
  const { mediator } = world;
  assert.ok(
    mediator !== undefined,
    "The world ranking players for apps are not stood up.",
  );
  const asking = askingOf(world);
  await keepingWhatCameOf(world, () =>
    mediator.query(
      new WorldRankingPlayersForApps(
        sport === "association croquet" ? "ac" : "gc",
        asking.changedSince,
        page,
        asking.pageSize,
      ),
    ),
  );
};

Given(
  "only the world ranking players changed since {string} are to be asked for",
  function (this: SpecWorld, moment: string) {
    askingOf(this).changedSince = ReadOnlyDate.from(new Date(moment));
  },
);

// Any number is a size for this step, so that one that cannot be asked for
// can be asked for and refused.
Given(
  /^pages of (-?[\d.]+) world ranking players? are to be asked for$/,
  function (this: SpecWorld, size: string) {
    askingOf(this).pageSize = Number(size);
  },
);

When(
  /^the (association croquet|golf croquet) players for apps are asked for$/,
  async function (this: SpecWorld, sport: string) {
    await ask(this, sport, 1);
  },
);

// Any number is a page for this step, so that one that cannot be asked for
// can be asked for and refused.
When(
  /^page (-?[\d.]+) of the (association croquet|golf croquet) players for apps is asked for$/,
  async function (this: SpecWorld, page: string, sport: string) {
    await ask(this, sport, Number(page));
  },
);

const pageAnswered = (world: SpecWorld): WorldRankingPlayersForAppsPage => {
  const answer = world.answer as WorldRankingPlayersForAppsPage | undefined;
  assert.ok(
    answer !== undefined && "players" in answer,
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return answer;
};

const answeredCalled = (
  world: SpecWorld,
  name: string,
): KeptWorldRankingPlayer => {
  const called = pageAnswered(world).players.filter(
    (player) => player.name === name,
  );
  assert.equal(
    called.length,
    1,
    `${String(called.length)} are called ${name}.`,
  );
  return called[0]!;
};

const names = (world: SpecWorld): string[] =>
  pageAnswered(world).players.map((player) => player.name);

Then(
  "the world ranking player {string} is answered",
  function (this: SpecWorld, name: string) {
    assert.ok(names(this).includes(name), `Answered ${inspect(names(this))}.`);
  },
);

Then(
  "the world ranking player {string} is not answered",
  function (this: SpecWorld, name: string) {
    assert.ok(!names(this).includes(name), `Answered ${inspect(names(this))}.`);
  },
);

Then(
  /^the (first|second) world ranking player answered is "([^"]*)"$/,
  function (this: SpecWorld, which: string, name: string) {
    assert.equal(names(this)[which === "first" ? 0 : 1], name);
  },
);

Then(
  /^the (first|second) world ranking player answered is from "([^"]*)"$/,
  function (this: SpecWorld, which: string, country: string) {
    const players = pageAnswered(this).players;
    assert.equal(players[which === "first" ? 0 : 1]?.country, country);
  },
);

Then(
  /^(\d+) world ranking players? (?:is|are) answered$/,
  function (this: SpecWorld, count: string) {
    assert.equal(pageAnswered(this).players.length, Number(count));
  },
);

Then(
  "the world ranking player {string} is answered with the world ranking number {int}",
  function (this: SpecWorld, name: string, number: number) {
    assert.equal(answeredCalled(this, name).worldRankingId, number);
  },
);

Then(
  "the world ranking player {string} is answered as from {string}",
  function (this: SpecWorld, name: string, country: string) {
    assert.equal(answeredCalled(this, name).country, country);
  },
);

Then(
  "the world ranking player {string} is answered as from no country",
  function (this: SpecWorld, name: string) {
    assert.equal(answeredCalled(this, name).country, undefined);
  },
);

Then(
  "the world ranking player {string} is answered as last changed at {string}",
  function (this: SpecWorld, name: string, moment: string) {
    assert.equal(
      answeredCalled(this, name).changedAt.toDate().toISOString(),
      new Date(moment).toISOString(),
    );
  },
);

Then(
  "the world ranking player {string} is answered as archived at {string}",
  function (this: SpecWorld, name: string, moment: string) {
    assert.equal(
      answeredCalled(this, name).archivedAt?.toDate().toISOString(),
      new Date(moment).toISOString(),
    );
  },
);

Then(
  "the world ranking player {string} is answered as not archived",
  function (this: SpecWorld, name: string) {
    assert.equal(answeredCalled(this, name).archivedAt, undefined);
  },
);
