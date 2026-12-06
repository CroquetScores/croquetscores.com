import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import {
  type TournamentAsPaged,
  TournamentPage,
} from "../../../../../src/application/operations/tournaments/TournamentPage.js";
import type { SpecWorld } from "../../../../support/world.js";
import { accountFor, ask, load, tournamentNamed } from "../aRequest.js";

// Where the tournament is found, its name, whether it is played by teams and
// its sport are said in the words every page of a tournament shares
// (GamesOfTournament.steps.ts, PublicRankingsOfTournament.steps.ts). What is
// here is asking, and what only this page is answered.

// The page answered, once it was not refused: a step reading it from a refused
// request would say the reader may do nothing when the truth is that nobody
// was told.
const answered = (world: SpecWorld): TournamentAsPaged => {
  assert.ok(
    world.answer !== undefined && world.failure === undefined,
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return world.answer as TournamentAsPaged;
};

const askFor = async (
  world: SpecWorld,
  emailAddress: string,
  address: string,
): Promise<void> => {
  const account = (await accountFor(world, emailAddress)).value;
  await ask(world, new TournamentPage(account, address));
};

// Where the tournament called `name` is found now, as the page is asked for it.
When(
  "the reader signed in to the account for {string} asks for the page of {string}",
  async function (this: SpecWorld, emailAddress: string, name: string) {
    const tournament = await load(this, tournamentNamed(this, name));
    await askFor(this, emailAddress, tournament.address.toString());
  },
);

When(
  "the reader signed in to the account for {string} asks for the page of the tournament at {string}",
  async function (this: SpecWorld, emailAddress: string, address: string) {
    await askFor(this, emailAddress, address);
  },
);

Then(
  "the tournament answered is {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(answered(this).id, tournamentNamed(this, name).value);
  },
);

const parts = {
  manager: "manager",
  scorer: "scorer",
  "world ranking officer": "rankingOfficer",
} as const;

Then(
  /^the reader is answered as a (manager|scorer|world ranking officer) of the tournament$/,
  function (this: SpecWorld, part: keyof typeof parts) {
    assert.equal(answered(this).part, parts[part]);
  },
);

Then(
  "the tournament answered asks its players' world ranking names in the sport {string}",
  function (this: SpecWorld, sport: string) {
    assert.equal(answered(this).worldRankingSport, sport);
  },
);

Then(
  "the tournament answered does not ask its players' world ranking names",
  function (this: SpecWorld) {
    assert.equal(answered(this).worldRankingSport, undefined);
  },
);

Then(
  /^the tournament answered (counts|does not count) towards the world rankings$/,
  function (this: SpecWorld, counts: string) {
    assert.equal(
      answered(this).countsTowardsWorldRankings,
      counts === "counts",
    );
  },
);

Then(
  "the tournament answered is usually played to {int} hoops",
  function (this: SpecWorld, hoops: number) {
    assert.equal(answered(this).usualMaximumHoops, hoops);
  },
);

Then(
  /^the reader is answered as (able|unable) to change its players' world ranking names$/,
  function (this: SpecWorld, able: string) {
    assert.equal(answered(this).mayChangeWorldRankingNames, able === "able");
  },
);

Then(
  /^the reader is answered as (able|unable) to write to its managers$/,
  function (this: SpecWorld, able: string) {
    assert.equal(answered(this).mayWriteToManagers, able === "able");
  },
);

Then(
  /^the reader is answered as (able|unable) to delete it$/,
  function (this: SpecWorld, able: string) {
    assert.equal(answered(this).mayDelete, able === "able");
  },
);
