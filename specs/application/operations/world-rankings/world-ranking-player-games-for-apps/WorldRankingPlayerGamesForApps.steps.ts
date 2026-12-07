// Telling an app a world ranking player's games
// (WorldRankingPlayerGamesForApps.feature), through a mediator with the
// handler standing on games kept in memory. Which games are a player's is
// what keeps them, and is held to its own feature through the API, so what is
// kept here is only what the asking is handed: each sport's players by the id
// the site gave them, and each player's games in the order they were kept.
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import { Mediator } from "../../../../../src/application/common/Mediator.js";
import {
  WorldRankingPlayerGamesForApps,
  type WorldRankingPlayerGamesForAppsPage,
} from "../../../../../src/application/operations/world-rankings/WorldRankingPlayerGamesForApps.js";
import { WorldRankingPlayerGamesForAppsHandler } from "../../../../../src/application/operations/world-rankings/WorldRankingPlayerGamesForAppsHandler.js";
import type { WorldRankingSport } from "../../../../../src/application/services/WorldRankingLists.js";
import type {
  KeptWorldRankingPlayerGame,
  WorldRankingPlayerGamesKept,
} from "../../../../../src/application/services/WorldRankingPlayers.js";
import { ReadOnlyDate } from "../../../../../src/domain/common/ReadOnlyDate.js";
import type { SpecWorld } from "../../../../support/world.js";
import { keepingWhatCameOf } from "../../accounts/roleRequests.js";

// Kept as the contract says it is: by sport, then by player, every game of a
// player whatever it is, and nothing at all for a player not kept, which is
// not the same as a player with no games.
class GamesKeptInMemory implements WorldRankingPlayerGamesKept {
  readonly players = new Map<
    WorldRankingSport,
    Map<string, KeptWorldRankingPlayerGame[]>
  >([
    ["ac", new Map()],
    ["gc", new Map()],
  ]);

  changedAfter(
    sport: WorldRankingSport,
    playerId: string,
    changedSince: ReadOnlyDate | undefined,
  ): Promise<readonly KeptWorldRankingPlayerGame[] | undefined> {
    const games = this.players.get(sport)?.get(playerId);
    return Promise.resolve(
      games?.filter(
        ({ changedAt }) =>
          changedSince === undefined ||
          changedAt.toDate() > changedSince.toDate(),
      ),
    );
  }
}

interface Telling {
  readonly kept: GamesKeptInMemory;
  // The id the site gave each player a scenario names, kept or not, so that
  // one not kept can still be asked about.
  readonly ids: Map<string, string>;
  page: number;
  pageSize: number;
  changedSince: ReadOnlyDate | undefined;
}

const tellings = new WeakMap<SpecWorld, Telling>();

const tellingOf = (world: SpecWorld): Telling => {
  const telling = tellings.get(world);
  assert.ok(
    telling !== undefined,
    "Telling world ranking players' games is not stood up.",
  );
  return telling;
};

const sportCalled = (sport: string): WorldRankingSport =>
  sport === "association croquet" ? "ac" : "gc";

const idOf = (telling: Telling, name: string): string => {
  const id = telling.ids.get(name) ?? `player-${telling.ids.size + 1}`;
  telling.ids.set(name, id);
  return id;
};

const gamesOf = (
  telling: Telling,
  name: string,
): KeptWorldRankingPlayerGame[] => {
  const id = telling.ids.get(name);
  const games = [...telling.kept.players.values()]
    .map((players) => (id === undefined ? undefined : players.get(id)))
    .find((found) => found !== undefined);
  assert.ok(games !== undefined, `"${name}" is not kept.`);
  return games;
};

// Everything but the id and the moment is the same for each, since what is
// told of a game is what keeps it and not the asking.
const gameCalled = (
  id: string,
  changedAt: ReadOnlyDate,
): KeptWorldRankingPlayerGame => ({
  id,
  tournamentId: "a-tournament",
  competitionId: "a-competition",
  won: true,
  score: "26",
  opponentScore: "17",
  opponentId: undefined,
  opponentName: "An Opponent",
  drawn: false,
  archived: false,
  withdrawn: false,
  addedAt: changedAt,
  changedAt,
});

const at = (moment: string): ReadOnlyDate =>
  ReadOnlyDate.from(new Date(moment));

const told = (world: SpecWorld): WorldRankingPlayerGamesForAppsPage => {
  assert.equal(
    world.failure,
    undefined,
    `The games were refused: ${inspect(world.failure)}`,
  );
  return world.answer as WorldRankingPlayerGamesForAppsPage;
};

Given(
  "the application's telling of world ranking players' games",
  function (this: SpecWorld) {
    const kept = new GamesKeptInMemory();
    const mediator = new Mediator();
    mediator.handleQuery(new WorldRankingPlayerGamesForAppsHandler(kept));
    this.mediator = mediator;
    tellings.set(this, {
      kept,
      ids: new Map(),
      page: 1,
      pageSize: 1,
      changedSince: undefined,
    });
  },
);

// A number as the scenario writes it, so that a page can be one that is not
// whole, or too large to be told apart from the one after it.
Given(
  /^the page of games asked for is (-?[\d.]+)$/,
  function (this: SpecWorld, page: string) {
    tellingOf(this).page = Number(page);
  },
);

Given(
  /^the page size of games asked for is (-?[\d.]+)$/,
  function (this: SpecWorld, size: string) {
    tellingOf(this).pageSize = Number(size);
  },
);

Given(
  "the games asked for are those changed since {string}",
  function (this: SpecWorld, moment: string) {
    tellingOf(this).changedSince = at(moment);
  },
);

Given(
  /^the (association croquet|golf croquet) player "([^"]*)" is kept$/,
  function (this: SpecWorld, sport: string, name: string) {
    const telling = tellingOf(this);
    telling.kept.players.get(sportCalled(sport))?.set(idOf(telling, name), []);
  },
);

Given(
  /^the (association croquet|golf croquet) player "([^"]*)" is not kept$/,
  function (this: SpecWorld, _sport: string, name: string) {
    idOf(tellingOf(this), name);
  },
);

Given(
  "{string} has the game {string} changed at {string}",
  function (this: SpecWorld, name: string, game: string, moment: string) {
    gamesOf(tellingOf(this), name).push(gameCalled(game, at(moment)));
  },
);

// Called "game 1" onwards, each changed a minute after the one before.
Given(
  "{string} has {int} games",
  function (this: SpecWorld, name: string, count: number) {
    const games = gamesOf(tellingOf(this), name);
    const first = Date.parse("2026-03-01T10:00:00.000Z");
    for (let each = 1; each <= count; each++) {
      games.push(
        gameCalled(
          `game ${each}`,
          ReadOnlyDate.from(new Date(first + each * 60_000)),
        ),
      );
    }
  },
);

// The query is made inside the asking, so that one refused as it is made is
// kept as a refusal, as one refused by its handler is.
When(
  /^the (association croquet|golf croquet) games of "([^"]*)" are asked for$/,
  async function (this: SpecWorld, sport: string, name: string) {
    const telling = tellingOf(this);
    const { mediator } = this;
    assert.ok(mediator !== undefined, "No mediator is stood up.");
    await keepingWhatCameOf(this, () =>
      mediator.query(
        new WorldRankingPlayerGamesForApps(
          sportCalled(sport),
          idOf(telling, name),
          telling.changedSince,
          telling.page,
          telling.pageSize,
        ),
      ),
    );
  },
);

Then(
  "game {int} of the page is {string}",
  function (this: SpecWorld, position: number, game: string) {
    const { games } = told(this);
    assert.equal(
      games[position - 1]?.id,
      game,
      `Told ${inspect(games.map(({ id }) => id))}.`,
    );
  },
);

Then("the page holds {int} games", function (this: SpecWorld, count: number) {
  assert.equal(told(this).games.length, count);
});

Then("there are {int} games in all", function (this: SpecWorld, count: number) {
  assert.equal(told(this).total, count);
});

Then("the page told is {int}", function (this: SpecWorld, page: number) {
  assert.equal(told(this).page, page);
});

Then(
  "the page size told is {int}",
  function (this: SpecWorld, pageSize: number) {
    assert.equal(told(this).pageSize, pageSize);
  },
);

Then("the next page is {int}", function (this: SpecWorld, page: number) {
  assert.equal(told(this).next, page);
});

Then("there is no next page", function (this: SpecWorld) {
  assert.equal(told(this).next, undefined);
});

Then(
  "the games last changed at {string}",
  function (this: SpecWorld, moment: string) {
    assert.equal(told(this).changedAt?.toDate().toISOString(), moment);
  },
);

Then("the games are not said to have changed", function (this: SpecWorld) {
  assert.equal(told(this).changedAt, undefined);
});
