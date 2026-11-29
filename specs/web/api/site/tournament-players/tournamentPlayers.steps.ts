// What a manager asks of the website's own interface for a tournament's
// players, and what they change in them (tournamentPlayers.feature).
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../../support/world.js";
import { answered, told } from "../../v1/apiOfApps.js";
import { within } from "../advantage/apiScene.js";
import { bare } from "../../v1/permissions/permissions.steps.js";
import { askedAsCaller, listOf } from "../asCaller.js";

const partOf = (id: string): string => id.slice(id.indexOf("/") + 1);

// An id of the right kind that nothing was ever made with.
const nobody = "00000000-0000-4000-8000-000000000001";

const playersAt = (world: WebWorld, tournament: string): string =>
  `/api/site/tournaments/${bare(world, tournament)}/players`;

const playerPart = (
  world: WebWorld,
  tournament: string,
  player: string,
): string => {
  const id = world.players.get(within(tournament, player));
  assert.ok(id !== undefined, `No player called ${player} in ${tournament}.`);
  return partOf(id);
};

// ---- The list

interface PlayerListed {
  name: string;
  representing?: string;
  handicap?: string;
  worldRankingName?: string;
  archived: boolean;
  hasPlayed: boolean;
  competitions: string[];
}

const listed = (world: WebWorld, name: string): PlayerListed => {
  const found = (listOf(world, "players") as PlayerListed[]).find(
    (each) => each.name === name,
  );
  assert.ok(found !== undefined, `"${name}" is not listed.`);
  return found;
};

When(
  "the players of the tournament {string} are asked for",
  async function (this: WebWorld, tournament: string) {
    await askedAsCaller(this, playersAt(this, tournament));
  },
);

When(
  "the players of a tournament that is not there are listed",
  async function (this: WebWorld) {
    await askedAsCaller(this, `/api/site/tournaments/${nobody}/players`);
  },
);

Then(
  "the player {string} listed represents {string}",
  function (this: WebWorld, name: string, representing: string) {
    assert.equal(listed(this, name).representing, representing);
  },
);

Then(
  "the player {string} listed has the handicap {string}",
  function (this: WebWorld, name: string, handicap: string) {
    assert.equal(listed(this, name).handicap, handicap);
  },
);

Then(
  /^the player "([^"]*)" listed is (not )?archived$/,
  function (this: WebWorld, name: string, not: string | null) {
    assert.equal(listed(this, name).archived, not === null);
  },
);

Then(
  /^the player "([^"]*)" listed has (not )?played$/,
  function (this: WebWorld, name: string, not: string | null) {
    assert.equal(listed(this, name).hasPlayed, not === null);
  },
);

Then(
  "the player {string} listed is in the competition {string}",
  function (this: WebWorld, name: string, competition: string) {
    assert.ok(listed(this, name).competitions.includes(competition));
  },
);

Then(
  "the player {string} listed is known to the world rankings as {string}",
  function (this: WebWorld, name: string, known: string) {
    assert.equal(listed(this, name).worldRankingName, known);
  },
);

// ---- Adding several

// What is written to be added, as the dialog sends it, kept beside the world
// rather than on it, which every scenario in specs/web shares.
interface Written {
  fields: string[];
  rows: string[][];
}
const writings = new WeakMap<WebWorld, Written>();
const writtenOf = (world: WebWorld): Written => {
  let found = writings.get(world);
  if (found === undefined) {
    found = { fields: [], rows: [] };
    writings.set(world, found);
  }
  return found;
};

const values = (written: string): string[] =>
  written.split(",").map((each) => each.trim());

Given(
  "the players are written with the fields {string}",
  function (this: WebWorld, fields: string) {
    writtenOf(this).fields = values(fields);
  },
);

Given("the players are written with no fields", function (this: WebWorld) {
  writtenOf(this).fields = [];
});

Given("the player is written {string}", function (this: WebWorld, row: string) {
  writtenOf(this).rows.push(values(row));
});

Given("{int} players are written", function (this: WebWorld, count: number) {
  for (let each = 1; each <= count; each++) {
    writtenOf(this).rows.push([`Player ${String(each)}`]);
  }
});

When(
  "the written players are added to {string}",
  async function (this: WebWorld, tournament: string) {
    await told(this, "POST", `${playersAt(this, tournament)}/many`, {
      ...writtenOf(this),
    });
  },
);

Then(
  "the website says {int} players were added",
  function (this: WebWorld, count: number) {
    assert.equal(
      answered(this).status,
      201,
      JSON.stringify(answered(this).body),
    );
    const { ids } = answered(this).body;
    assert.ok(Array.isArray(ids));
    assert.equal(ids.length, count);
  },
);

// ---- Pairs

When(
  "the pair of {string} and {string} is made in {string}",
  async function (
    this: WebWorld,
    first: string,
    second: string,
    tournament: string,
  ) {
    await told(
      this,
      "POST",
      `/api/site/tournaments/${bare(this, tournament)}/pairs`,
      {
        first: playerPart(this, tournament, first),
        second: playerPart(this, tournament, second),
      },
    );
  },
);

When(
  "the pair of {string} and a player who is not there is made in {string}",
  async function (this: WebWorld, first: string, tournament: string) {
    await told(
      this,
      "POST",
      `/api/site/tournaments/${bare(this, tournament)}/pairs`,
      { first: playerPart(this, tournament, first), second: nobody },
    );
  },
);

Then(
  "the website says the pair is called {string}",
  function (this: WebWorld, name: string) {
    assert.equal(
      answered(this).status,
      201,
      JSON.stringify(answered(this).body),
    );
    assert.equal(answered(this).body["name"], name);
  },
);

// ---- Correcting a player

const calledAs = new WeakMap<WebWorld, string>();

Given(
  "the player is to be called {string}",
  function (this: WebWorld, name: string) {
    calledAs.set(this, name);
  },
);

const correct = async (
  world: WebWorld,
  tournament: string,
  part: string,
  called: string,
): Promise<void> => {
  await told(world, "PUT", `${playersAt(world, tournament)}/${part}`, {
    name: calledAs.get(world) ?? called,
    ...world.ofTheNextPlayer,
  });
};

When(
  "the player {string} of {string} is corrected",
  async function (this: WebWorld, player: string, tournament: string) {
    await correct(
      this,
      tournament,
      playerPart(this, tournament, player),
      player,
    );
  },
);

When(
  "a player who is not there is corrected in {string}",
  async function (this: WebWorld, tournament: string) {
    await correct(this, tournament, nobody, "Nobody");
  },
);

// ---- The world ranking name

const rankingNames = new WeakMap<WebWorld, string>();

Given(
  "the world ranking name to set is {string}",
  function (this: WebWorld, name: string) {
    rankingNames.set(this, name);
  },
);

const changeRankingName = async (
  world: WebWorld,
  tournament: string,
  part: string,
): Promise<void> => {
  await told(
    world,
    "PUT",
    `${playersAt(world, tournament)}/${part}/world-ranking-name`,
    { worldRankingName: rankingNames.get(world) ?? "" },
  );
};

When(
  "the world ranking name of {string} in {string} is changed",
  async function (this: WebWorld, player: string, tournament: string) {
    await changeRankingName(
      this,
      tournament,
      playerPart(this, tournament, player),
    );
  },
);

When(
  "the world ranking name of a player who is not there in {string} is changed",
  async function (this: WebWorld, tournament: string) {
    await changeRankingName(this, tournament, nobody);
  },
);
