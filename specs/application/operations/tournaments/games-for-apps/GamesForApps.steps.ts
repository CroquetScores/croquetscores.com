import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import {
  type GameForApps,
  GamesForApps,
  type GamesToTell,
  type MatchForApps,
} from "../../../../../src/application/operations/tournaments/GamesForApps.js";
import type { SpecWorld } from "../../../../support/world.js";
import type { TournamentId } from "../../../../../src/domain/aggregates/tournaments/primitives/TournamentId.js";
import type { Tournament } from "../../../../../src/domain/aggregates/tournaments/Tournament.js";
import { playerNamed } from "../../../../domain/aggregates/tournaments/tournament/aTournament.js";
import { ask, load, noTournament, tournamentNamed } from "../aRequest.js";
import { competitionIn } from "../requests.js";

// What an app asks for the games of a competition by, and what it is told.
// The tournament and the competition are named in the scenario, and asked for
// by their ids, as an app has them.

interface Ids {
  readonly tournament: TournamentId;
  readonly competition: string;
}

interface Asking {
  // The ids an app was given of each competition, by the tournament's name
  // and the competition's, as the scenario said it knows them.
  readonly known: Map<string, Ids>;
  // The ids last asked by, whose tournament's players are named by the steps
  // that look at who was told.
  asked: Ids | undefined;
}

const askings = new WeakMap<SpecWorld, Asking>();

const askingOf = (world: SpecWorld): Asking => {
  let asking = askings.get(world);
  if (asking === undefined) {
    asking = { known: new Map(), asked: undefined };
    askings.set(world, asking);
  }
  return asking;
};

// The ids of the competition `competition` of the tournament `tournament`:
// those the app was given, where the scenario said it knows them, and
// otherwise as the tournament has them now.
const idsOf = async (
  world: SpecWorld,
  tournament: string,
  competition: string,
): Promise<Ids> => {
  const known = askingOf(world).known.get(`${tournament}\n${competition}`);
  if (known !== undefined) return known;
  const id = tournamentNamed(world, tournament);
  return {
    tournament: id,
    competition: (await competitionIn(world, id, competition)).value,
  };
};

// Asks with nobody signed in. The query is made here rather than in `ask`,
// since what is not text is refused as it is made.
const asking = async (
  world: SpecWorld,
  website: unknown,
  tournament: unknown,
  competition: unknown,
): Promise<void> => {
  let query: GamesForApps;
  try {
    query = new GamesForApps(
      website as string,
      tournament as string,
      competition as string,
    );
  } catch (failure) {
    world.answer = undefined;
    world.failure = failure;
    return;
  }
  await ask(world, query);
};

// Asks by the ids `ids`, and keeps them, so that what is told can be looked
// at against the tournament they name.
const askingBy = async (
  world: SpecWorld,
  website: string,
  ids: Ids,
): Promise<void> => {
  askingOf(world).asked = ids;
  await asking(world, website, ids.tournament.value, ids.competition);
};

const told = (world: SpecWorld): GamesToTell => {
  assert.ok(
    world.answer !== undefined && world.failure === undefined,
    `Nothing was told: ${inspect(world.failure)}`,
  );
  return world.answer as GamesToTell;
};

const gamesTold = (world: SpecWorld): readonly GameForApps[] => {
  const answer = told(world);
  assert.ok("games" in answer, "The games were told under matches.");
  return answer.games;
};

const matchesTold = (world: SpecWorld): readonly MatchForApps[] => {
  const answer = told(world);
  assert.ok("matches" in answer, "The games were not told under matches.");
  return answer.matches;
};

const places = ["first", "second", "third"];

const at = <T>(list: readonly T[], which: string, what: string): T => {
  const found = list[places.indexOf(which)];
  assert.ok(found !== undefined, `No ${which} ${what} was told.`);
  return found;
};

const gameTold = (world: SpecWorld, which: string): GameForApps =>
  at(gamesTold(world), which, "game");

const matchTold = (world: SpecWorld, which: string): MatchForApps =>
  at(matchesTold(world), which, "match");

// The tournament asked about, as its stream reads now.
const askedAbout = async (world: SpecWorld): Promise<Tournament> => {
  const { asked } = askingOf(world);
  assert.ok(asked !== undefined, "No tournament was asked about.");
  return load(world, asked.tournament);
};

Given(
  "an app knows the ids of {string} of {string}",
  async function (this: SpecWorld, competition: string, tournament: string) {
    askingOf(this).known.set(
      `${tournament}\n${competition}`,
      await idsOf(this, tournament, competition),
    );
  },
);

When(
  "an app asks for the games of {string} of {string}",
  async function (this: SpecWorld, competition: string, tournament: string) {
    const ids = await idsOf(this, tournament, competition);
    await askingBy(this, "croquetscores.com", ids);
  },
);

When(
  "an app on {string} asks for the games of {string} of {string}",
  async function (
    this: SpecWorld,
    website: string,
    competition: string,
    tournament: string,
  ) {
    const ids = await idsOf(this, tournament, competition);
    await askingBy(this, website, ids);
  },
);

When(
  "an app asks for the games of {string} of {string} under {string}",
  async function (
    this: SpecWorld,
    competition: string,
    tournament: string,
    under: string,
  ) {
    const { competition: id } = await idsOf(this, tournament, competition);
    await askingBy(this, "croquetscores.com", {
      tournament: tournamentNamed(this, under),
      competition: id,
    });
  },
);

When(
  "an app asks for the games of a competition {string} does not have",
  async function (this: SpecWorld, tournament: string) {
    const id = tournamentNamed(this, tournament);
    await askingBy(this, "croquetscores.com", {
      tournament: id,
      competition: (await competitionIn(this, id, undefined)).value,
    });
  },
);

When(
  "an app asks for the games of a competition of a tournament there is not",
  async function (this: SpecWorld) {
    await askingBy(this, "croquetscores.com", {
      tournament: noTournament(),
      competition: noTournament().value,
    });
  },
);

When(
  "an app asks for the games of a competition by something that is not text",
  async function (this: SpecWorld) {
    await asking(this, "croquetscores.com", 42, 42);
  },
);

// The competition -------------------------------------------------------------

Then("the competition told is the one asked for", function (this: SpecWorld) {
  assert.equal(told(this).competition.id, askingOf(this).asked?.competition);
});

Then(
  "the competition told is called {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(told(this).competition.name, name);
  },
);

Then(
  "the competition told is a {string}",
  function (this: SpecWorld, kind: string) {
    assert.equal(told(this).competition.kind, kind);
  },
);

Then(
  "the competition told last changed at {string}",
  function (this: SpecWorld, moment: string) {
    assert.equal(
      told(this).competition.changedAt.toISOString(),
      new Date(moment).toISOString(),
    );
  },
);

// The games of a block, a Swiss or a knockout -----------------------------

Then("{int} games are told", function (this: SpecWorld, count: number) {
  assert.equal(gamesTold(this).length, count);
});

Then(
  /^the (first|second|third) game told is of "(.*)" beating "(.*)"$/,
  function (this: SpecWorld, which: string, winner: string, loser: string) {
    const game = gameTold(this, which);
    assert.deepEqual([game.winner.name, game.loser.name], [winner, loser]);
  },
);

Then(
  /^the (winner|loser) of the first game told is told by the id of "(.*)"$/,
  async function (this: SpecWorld, side: string, name: string) {
    const game = gameTold(this, "first");
    const told = side === "winner" ? game.winner : game.loser;
    assert.equal(
      told.playerId,
      playerNamed(await askedAbout(this), name).id.value,
    );
  },
);

Then(
  /^the first game told was (won|lost) with "(.*)"$/,
  function (this: SpecWorld, side: string, score: string) {
    const game = gameTold(this, "first");
    assert.equal(side === "won" ? game.winner.score : game.loser.score, score);
  },
);

Then(
  /^the (first|second) game told is (not )?drawn$/,
  function (this: SpecWorld, which: string, not: string | null | undefined) {
    assert.equal(gameTold(this, which).drawn, !not);
  },
);

Then(
  /^the first game told is (not )?withdrawn$/,
  function (this: SpecWorld, not: string | null | undefined) {
    assert.equal(gameTold(this, "first").withdrawn, !not);
  },
);

Then(
  "the first game told last changed at {string}",
  function (this: SpecWorld, moment: string) {
    assert.equal(
      gameTold(this, "first").changedAt.toISOString(),
      new Date(moment).toISOString(),
    );
  },
);

Then(
  /^the (first|third) game told was played in round (\d+)$/,
  function (this: SpecWorld, which: string, round: string) {
    assert.equal(gameTold(this, which).round, Number(round));
  },
);

Then("the first game told was played in no round", function (this: SpecWorld) {
  assert.equal(gameTold(this, "first").round, undefined);
});

// The matches of a test -------------------------------------------------------

Then(
  /^(\d+) match(?:es)? (?:is|are) told$/,
  function (this: SpecWorld, count: string) {
    assert.equal(matchesTold(this).length, Number(count));
  },
);

Then(
  /^the (first|second) side of the (first|second) match told is "(.*)"$/,
  function (this: SpecWorld, side: string, which: string, name: string) {
    const match = matchTold(this, which);
    assert.equal(match.players[side === "first" ? 0 : 1].name, name);
  },
);

Then(
  /^the first side of the first match told is told by the id of "(.*)" of the team "(.*)"$/,
  async function (this: SpecWorld, name: string, team: string) {
    const player = (await askedAbout(this)).teams
      .find((each) => each.name.toString() === team)
      ?.players.find((each) => each.name.toString() === name);
    assert.ok(player !== undefined, `${team} has no player ${name}.`);
    assert.equal(matchTold(this, "first").players[0].playerId, player.id.value);
  },
);

Then(
  "the first match told has {int} games",
  function (this: SpecWorld, count: number) {
    assert.equal(matchTold(this, "first").games.length, count);
  },
);

Then(
  /^the (first|second) game of the first match told is of "(.*)" beating "(.*)"$/,
  function (this: SpecWorld, which: string, winner: string, loser: string) {
    const game = at(matchTold(this, "first").games, which, "game");
    assert.deepEqual([game.winner.name, game.loser.name], [winner, loser]);
  },
);
