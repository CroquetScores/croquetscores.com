import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import {
  type StandingForApps,
  StandingsForApps,
  type StandingsToTell,
} from "../../../../../src/application/operations/tournaments/StandingsForApps.js";
import { CompetitionId } from "../../../../../src/domain/aggregates/tournaments/primitives/CompetitionId.js";
import type { SpecWorld } from "../../../../support/world.js";
import {
  competitionNamed,
  playerNamed,
} from "../../../../domain/aggregates/tournaments/tournament/aTournament.js";
import { inHandOf, load, tournamentNamed } from "../aRequest.js";

// The competition and the tournament are named as the scenario calls them and
// asked for by their ids, as an app is given them. Asked with nobody signed in.

const asked = async (
  world: SpecWorld,
  website: unknown,
  tournament: unknown,
  competition: unknown,
): Promise<void> => {
  world.answer = undefined;
  world.failure = undefined;
  try {
    world.answer = await inHandOf(world).ask(
      new StandingsForApps(
        website as string,
        tournament as string,
        competition as string,
      ),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

const askedFor = async (
  world: SpecWorld,
  website: string,
  competition: string,
  tournament: string,
): Promise<void> => {
  const id = tournamentNamed(world, tournament);
  const held = await load(world, id);
  // An archived competition is renamed "Block A (1)" so that its name is free
  // again, and is still asked for by what the scenario called it.
  const found =
    held.competitions.find(
      ({ reference }) => reference.name.toString() === competition,
    ) ??
    held.competitions.find(({ reference }) =>
      reference.name.toString().startsWith(`${competition} (`),
    ) ??
    competitionNamed(held, competition);
  await asked(world, website, id.value, found.reference.id.value);
};

const answered = (world: SpecWorld): StandingsToTell => {
  assert.ok(
    world.answer !== undefined && world.failure === undefined,
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return world.answer as StandingsToTell;
};

const lineOf = (world: SpecWorld, name: string): StandingForApps => {
  const line = answered(world).standings.find((each) => each.name === name);
  assert.ok(line !== undefined, `${name} has no line.`);
  return line;
};

const places = ["first", "second", "third"];

// Asking ------------------------------------------------------------------------

When(
  "the standings of {string} of {string} are asked for",
  async function (this: SpecWorld, competition: string, tournament: string) {
    await askedFor(this, "croquetscores.com", competition, tournament);
  },
);

When(
  "the standings of {string} of {string} are asked for on the website {string}",
  async function (
    this: SpecWorld,
    competition: string,
    tournament: string,
    website: string,
  ) {
    await askedFor(this, website, competition, tournament);
  },
);

When(
  "the standings of a competition {string} has not got are asked for",
  async function (this: SpecWorld, tournament: string) {
    await asked(
      this,
      "croquetscores.com",
      tournamentNamed(this, tournament).value,
      CompetitionId.create().value,
    );
  },
);

When(
  "the standings are asked for by something that is not text",
  async function (this: SpecWorld) {
    await asked(this, "croquetscores.com", 42, 42);
  },
);

// The competition -----------------------------------------------------------------

Then(
  "the standings answered are of the competition {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(answered(this).competition.name, name);
  },
);

Then(
  /^the standings answered are of a (block|Swiss)$/,
  function (this: SpecWorld, kind: string) {
    assert.equal(answered(this).competition.kind, kind.toLowerCase());
  },
);

// The lines -----------------------------------------------------------------------

Then(
  "the standings answered have {int} lines",
  function (this: SpecWorld, count: number) {
    assert.equal(answered(this).standings.length, count);
  },
);

Then(
  /^the (first|second|third) line of the standings is of "(.*)"$/,
  function (this: SpecWorld, which: string, name: string) {
    assert.equal(answered(this).standings[places.indexOf(which)]?.name, name);
  },
);

Then(
  "the line of {string} is of the player {string} of {string}",
  async function (
    this: SpecWorld,
    name: string,
    player: string,
    tournamentName: string,
  ) {
    const tournament = await load(this, tournamentNamed(this, tournamentName));
    assert.equal(
      lineOf(this, name).playerId,
      playerNamed(tournament, player).id.value,
    );
  },
);

Then(
  "the line of {string} has {int} played",
  function (this: SpecWorld, name: string, count: number) {
    assert.equal(lineOf(this, name).played, count);
  },
);

Then(
  "the line of {string} has {int} won",
  function (this: SpecWorld, name: string, count: number) {
    assert.equal(lineOf(this, name).won, count);
  },
);

Then(
  "the line of {string} has {int} lost",
  function (this: SpecWorld, name: string, count: number) {
    assert.equal(lineOf(this, name).lost, count);
  },
);

Then(
  "the line of {string} has {int} games won",
  function (this: SpecWorld, name: string, count: number) {
    assert.equal(lineOf(this, name).gamesWon, count);
  },
);

Then(
  "the line of {string} has net games of {int}",
  function (this: SpecWorld, name: string, count: number) {
    assert.equal(lineOf(this, name).netGames, count);
  },
);

Then(
  "the line of {string} has net hoops of {int}",
  function (this: SpecWorld, name: string, count: number) {
    assert.equal(lineOf(this, name).netHoops, count);
  },
);

Then(
  "the line of {string} says nothing of matches lost",
  function (this: SpecWorld, name: string) {
    assert.equal(lineOf(this, name).lost, undefined);
  },
);

Then(
  "the line of {string} says nothing of games won",
  function (this: SpecWorld, name: string) {
    assert.equal(lineOf(this, name).gamesWon, undefined);
  },
);

Then(
  "the line of {string} says nothing of net games",
  function (this: SpecWorld, name: string) {
    assert.equal(lineOf(this, name).netGames, undefined);
  },
);

Then(
  "the line of {string} is placed {int}",
  function (this: SpecWorld, name: string, place: number) {
    assert.equal(lineOf(this, name).position, place);
  },
);

Then(
  "the line of {string} has no place",
  function (this: SpecWorld, name: string) {
    assert.equal(lineOf(this, name).position, undefined);
  },
);

Then(
  /^the line of "(.*)" is (not )?shared$/,
  function (this: SpecWorld, name: string, not: string | null) {
    assert.equal(lineOf(this, name).shared, not === null);
  },
);

Then(
  /^the line of "(.*)" is (not )?withdrawn$/,
  function (this: SpecWorld, name: string, not: string | null) {
    assert.equal(lineOf(this, name).withdrawn, not === null);
  },
);
