// What a manager or a scorer asks of the website's own interface for a
// tournament's competitions, their players, their games and the teams of a
// test, and what a manager changes in them (competitions.feature).
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../../support/world.js";
import { told } from "../../v1/apiOfApps.js";
import { within } from "../advantage/apiScene.js";
import { bare } from "../../v1/permissions/permissions.steps.js";
import { askedAsCaller, listOf } from "../asCaller.js";

const partOf = (id: string): string => id.slice(id.indexOf("/") + 1);

// An id of the right kind that nothing was ever made with.
const nobody = "00000000-0000-4000-8000-000000000001";

const competitionPart = (
  world: WebWorld,
  tournament: string,
  competition: string,
): string => {
  const id = world.competitions.get(within(tournament, competition));
  assert.ok(id !== undefined, `No competition called ${competition}.`);
  return partOf(id);
};

const competitionsAt = (world: WebWorld, tournament: string): string =>
  `/api/site/tournaments/${bare(world, tournament)}/competitions`;

const notThere = `/api/site/tournaments/${nobody}`;

// ---- The list

When(
  "the competitions of {string} are asked for",
  async function (this: WebWorld, tournament: string) {
    await askedAsCaller(this, competitionsAt(this, tournament));
  },
);

When(
  "the competitions of a tournament that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, `${notThere}/competitions`);
  },
);

interface CompetitionListed {
  name: string;
  slug: string;
  kind: string;
  archived: boolean;
  bestOf?: number;
  rounds?: number;
}

const competitionsOf = (world: WebWorld): readonly CompetitionListed[] =>
  listOf(world, "competitions") as readonly CompetitionListed[];

const competitionListed = (
  world: WebWorld,
  name: string,
): CompetitionListed => {
  const found = competitionsOf(world).find((each) => each.name === name);
  assert.ok(
    found !== undefined,
    `"${name}" is not listed: ${JSON.stringify(competitionsOf(world).map((each) => each.name))}`,
  );
  return found;
};

Then(
  "the competitions listed hold {string}",
  function (this: WebWorld, name: string) {
    competitionListed(this, name);
  },
);

Then(
  "the competitions listed do not hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(
      !competitionsOf(this).some((each) => each.name === name),
      `"${name}" is listed.`,
    );
  },
);

Then(
  "the competitions listed hold {string} before {string}",
  function (this: WebWorld, first: string, second: string) {
    const names = competitionsOf(this).map((each) => each.name);
    assert.ok(
      names.includes(first) && names.includes(second),
      `Both are not listed: ${names.join(", ")}`,
    );
    assert.ok(names.indexOf(first) < names.indexOf(second));
  },
);

Then(
  "the competition {string} listed is found at {string}",
  function (this: WebWorld, name: string, slug: string) {
    assert.equal(competitionListed(this, name).slug, slug);
  },
);

Then(
  "the competition {string} listed is a {string}",
  function (this: WebWorld, name: string, kind: string) {
    assert.equal(competitionListed(this, name).kind, kind);
  },
);

Then(
  "the competition {string} listed is archived",
  function (this: WebWorld, name: string) {
    assert.equal(competitionListed(this, name).archived, true);
  },
);

Then(
  "the competition {string} listed has matches that are the best of {int}",
  function (this: WebWorld, name: string, bestOf: number) {
    assert.equal(competitionListed(this, name).bestOf, bestOf);
  },
);

Then(
  "the competition {string} listed has each two players playing {int} matches",
  function (this: WebWorld, name: string, rounds: number) {
    assert.equal(competitionListed(this, name).rounds, rounds);
  },
);

// ---- The names

When(
  "the names of competitions for {string} are asked for",
  async function (this: WebWorld, tournament: string) {
    await askedAsCaller(
      this,
      `/api/site/tournaments/${bare(this, tournament)}/competition-names`,
    );
  },
);

Then(
  "the names offered hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(listOf(this, "names").includes(name), `"${name}" is not there.`);
  },
);

Then(
  "the names offered do not hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(!listOf(this, "names").includes(name), `"${name}" is there.`);
  },
);

Then(
  "the names offered hold {string} once",
  function (this: WebWorld, name: string) {
    assert.equal(
      listOf(this, "names").filter((each) => each === name).length,
      1,
    );
  },
);

// ---- Changing a competition

interface Change {
  name: string | undefined;
  bestOf: number;
  rounds: number;
}
const changes = new WeakMap<WebWorld, Change>();
const changeOf = (world: WebWorld): Change => {
  let found = changes.get(world);
  if (found === undefined) {
    found = { name: undefined, bestOf: 1, rounds: 1 };
    changes.set(world, found);
  }
  return found;
};

Given(
  "the competition is to be called {string}",
  function (this: WebWorld, name: string) {
    changeOf(this).name = name;
  },
);

Given(
  "each match is to be the best of {int}",
  function (this: WebWorld, bestOf: number) {
    changeOf(this).bestOf = bestOf;
  },
);

Given(
  "each two players are to play {int} matches",
  function (this: WebWorld, rounds: number) {
    changeOf(this).rounds = rounds;
  },
);

const change = async (
  world: WebWorld,
  tournament: string,
  competition: string,
  called: string,
): Promise<void> => {
  const { name, bestOf, rounds } = changeOf(world);
  await told(world, "PUT", `${tournament}/${competition}`, {
    kind: "block",
    name: name ?? called,
    bestOf,
    rounds,
  });
};

When(
  "the competition {string} of {string} is changed",
  async function (this: WebWorld, competition: string, tournament: string) {
    await change(
      this,
      competitionsAt(this, tournament),
      competitionPart(this, tournament, competition),
      competition,
    );
  },
);

When(
  "a competition that is not there is changed",
  async function (this: WebWorld) {
    await change(
      this,
      competitionsAt(this, "Spring Open"),
      nobody,
      "Nothing Here",
    );
  },
);

// ---- The players

interface PlayerListed {
  name: string;
  withdrawn: boolean;
  hasGamesInUse: boolean;
  carryForward: Record<string, number | null | undefined>;
}

const playersOf = (world: WebWorld): readonly PlayerListed[] =>
  listOf(world, "players") as readonly PlayerListed[];

const playerListed = (world: WebWorld, name: string): PlayerListed => {
  const found = playersOf(world).find((each) => each.name === name);
  assert.ok(found !== undefined, `"${name}" is not listed.`);
  return found;
};

When(
  "the players of {string} of {string} are asked for",
  async function (this: WebWorld, competition: string, tournament: string) {
    await askedAsCaller(
      this,
      `${competitionsAt(this, tournament)}/${competitionPart(this, tournament, competition)}/players`,
    );
  },
);

When(
  "the players of a competition that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(
      this,
      `${competitionsAt(this, "Spring Open")}/${nobody}/players`,
    );
  },
);

When(
  "the players of a tournament that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, `${notThere}/competitions/${nobody}/players`);
  },
);

Then(
  "the players listed hold {string}",
  function (this: WebWorld, name: string) {
    playerListed(this, name);
  },
);

Then(
  "the players listed do not hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(
      !playersOf(this).some((each) => each.name === name),
      `"${name}" is listed.`,
    );
  },
);

Then(
  "the players listed hold {string} before {string}",
  function (this: WebWorld, first: string, second: string) {
    const names = playersOf(this).map((each) => each.name);
    assert.ok(names.includes(first) && names.includes(second));
    assert.ok(names.indexOf(first) < names.indexOf(second));
  },
);

Then(
  /^the player "([^"]*)" listed is (not )?withdrawn$/,
  function (this: WebWorld, name: string, not: string | null) {
    assert.equal(playerListed(this, name).withdrawn, not === null);
  },
);

Then(
  /^the player "([^"]*)" listed has (no|a) game in use$/,
  function (this: WebWorld, name: string, which: string) {
    assert.equal(playerListed(this, name).hasGamesInUse, which === "a");
  },
);

// ---- What is carried forward

const counts: Readonly<Record<string, string>> = {
  "match wins": "matchWins",
  "match losses": "matchLosses",
  "game wins": "gameWins",
  "game losses": "gameLosses",
  "hoops for": "hoopsFor",
  "hoops against": "hoopsAgainst",
};
const countNames = Object.keys(counts).join("|");

// What the manager is about to say, as it was typed, kept beside the world
// rather than on it, which every scenario in specs/web shares.
const toSet = new WeakMap<WebWorld, Record<string, string>>();

Given(
  new RegExp(`^the carry forward to set is "([^"]*)" for the (${countNames})$`),
  function (this: WebWorld, typed: string, count: string) {
    toSet.set(this, { ...toSet.get(this), [counts[count]!]: typed });
  },
);

When(
  "the carry forward of {string} in {string} of {string} is changed",
  async function (
    this: WebWorld,
    player: string,
    competition: string,
    tournament: string,
  ) {
    const entered = this.entered.get(
      within(within(tournament, competition), player),
    );
    assert.ok(entered !== undefined, `${player} is not in ${competition}.`);
    await told(
      this,
      "PUT",
      `${competitionsAt(this, tournament)}/${competitionPart(this, tournament, competition)}/players/${partOf(entered)}/carry-forward`,
      toSet.get(this) ?? {},
    );
  },
);

Then(
  new RegExp(
    `^the player "([^"]*)" listed carries (\\d+) (${countNames}) forward$`,
  ),
  function (this: WebWorld, name: string, count: string, which: string) {
    assert.equal(
      playerListed(this, name).carryForward[counts[which]!],
      Number(count),
    );
  },
);

Then(
  new RegExp(
    `^the player "([^"]*)" listed carries no (${countNames}) forward$`,
  ),
  function (this: WebWorld, name: string, which: string) {
    const carried = playerListed(this, name).carryForward[counts[which]!];
    assert.ok(carried === undefined || carried === null, String(carried));
  },
);

// ---- The games

interface GameListed {
  winner: string;
  loser: string;
  winnerScore: string;
  loserScore: string;
  archived: boolean;
  withdrawn: boolean;
}

const gamesOf = (world: WebWorld): readonly GameListed[] =>
  listOf(world, "games") as readonly GameListed[];

const gameWonBy = (world: WebWorld, winner: string): GameListed => {
  const found = gamesOf(world).find((each) => each.winner === winner);
  assert.ok(found !== undefined, `No game was won by ${winner}.`);
  return found;
};

When(
  "the games of {string} of {string} are asked for",
  async function (this: WebWorld, competition: string, tournament: string) {
    await askedAsCaller(
      this,
      `${competitionsAt(this, tournament)}/${competitionPart(this, tournament, competition)}/games`,
    );
  },
);

When(
  "the games of a competition that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(
      this,
      `${competitionsAt(this, "Spring Open")}/${nobody}/games`,
    );
  },
);

When(
  "the games of a tournament that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, `${notThere}/competitions/${nobody}/games`);
  },
);

Then(
  "the game won by {string} is lost by {string}",
  function (this: WebWorld, winner: string, loser: string) {
    assert.equal(gameWonBy(this, winner).loser, loser);
  },
);

Then(
  "the game won by {string} was won with {string}",
  function (this: WebWorld, winner: string, score: string) {
    assert.equal(gameWonBy(this, winner).winnerScore, score);
  },
);

Then(
  "the game won by {string} was lost with {string}",
  function (this: WebWorld, winner: string, score: string) {
    assert.equal(gameWonBy(this, winner).loserScore, score);
  },
);

Then(
  /^the game won by "([^"]*)" is (not )?archived$/,
  function (this: WebWorld, winner: string, not: string | null) {
    assert.equal(gameWonBy(this, winner).archived, not === null);
  },
);

Then(
  "the game won by {string} is withdrawn",
  function (this: WebWorld, winner: string) {
    assert.equal(gameWonBy(this, winner).withdrawn, true);
  },
);

Then("the games listed are none", function (this: WebWorld) {
  assert.deepEqual(gamesOf(this), []);
});

// ---- The teams of a test

interface TeamListed {
  name: string;
  shortName: string;
  players: { name: string }[];
}

const teamsOf = (world: WebWorld): readonly TeamListed[] =>
  listOf(world, "teams") as readonly TeamListed[];

When(
  "the teams of the test {string} of {string} are asked for",
  async function (this: WebWorld, test: string, tournament: string) {
    const kept = this.tests.get(within(tournament, test));
    assert.ok(kept !== undefined, `No test called ${test}.`);
    await askedAsCaller(
      this,
      `${competitionsAt(this, tournament)}/${partOf(kept.id)}/teams`,
    );
  },
);

When(
  "the teams of the competition {string} of {string} are asked for",
  async function (this: WebWorld, competition: string, tournament: string) {
    await askedAsCaller(
      this,
      `${competitionsAt(this, tournament)}/${competitionPart(this, tournament, competition)}/teams`,
    );
  },
);

When(
  "the teams of a competition that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(
      this,
      `${competitionsAt(this, "Spring Tests")}/${nobody}/teams`,
    );
  },
);

const sides = ["first", "second"];

Then(
  /^the (first|second) team is "([^"]*)"$/,
  function (this: WebWorld, which: string, name: string) {
    assert.equal(teamsOf(this)[sides.indexOf(which)]?.name, name);
  },
);

Then(
  /^the (first|second) team is known for short as "([^"]*)"$/,
  function (this: WebWorld, which: string, shortName: string) {
    assert.equal(teamsOf(this)[sides.indexOf(which)]?.shortName, shortName);
  },
);

Then(
  /^the (first|second) team's players hold "([^"]*)"$/,
  function (this: WebWorld, which: string, name: string) {
    assert.ok(
      teamsOf(this)[sides.indexOf(which)]?.players.some(
        (each) => each.name === name,
      ),
      `${name} is not there.`,
    );
  },
);

Then(
  /^the (first|second) team's players hold nobody$/,
  function (this: WebWorld, which: string) {
    assert.deepEqual(teamsOf(this)[sides.indexOf(which)]?.players, []);
  },
);
