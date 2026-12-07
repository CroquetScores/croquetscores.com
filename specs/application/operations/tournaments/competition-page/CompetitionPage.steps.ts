import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import {
  type CompetitionAsPaged,
  CompetitionPage,
} from "../../../../../src/application/operations/tournaments/CompetitionPage.js";
import type { SpecWorld } from "../../../../support/world.js";
import { competitionNamed } from "../../../../domain/aggregates/tournaments/tournament/aTournament.js";
import {
  accountFor,
  ask,
  heldAccount,
  load,
  tournamentNamed,
} from "../aRequest.js";

// The page is asked for as the address in the reader's browser names it: the
// tournament by where it is found and the competition by its slug, each read
// from what the tournament the scenario names is now.
const askedFor = async (
  world: SpecWorld,
  account: string,
  address: string,
  slug: string,
): Promise<void> => {
  await ask(world, new CompetitionPage(account, address, slug));
};

const addressOf = async (world: SpecWorld, name: string): Promise<string> =>
  (await load(world, tournamentNamed(world, name))).address.toString();

const slugOf = async (
  world: SpecWorld,
  competition: string,
  tournament: string,
): Promise<string> =>
  competitionNamed(
    await load(world, tournamentNamed(world, tournament)),
    competition,
  ).reference.slug.toString();

When(
  "the reader signed in to the account for {string} asks for the page of {string} of {string}",
  async function (
    this: SpecWorld,
    address: string,
    competition: string,
    tournament: string,
  ) {
    await askedFor(
      this,
      (await accountFor(this, address)).value,
      await addressOf(this, tournament),
      await slugOf(this, competition, tournament),
    );
  },
);

When(
  "the reader signed in to that account asks for the page of {string} of {string}",
  async function (this: SpecWorld, competition: string, tournament: string) {
    await askedFor(
      this,
      heldAccount(this),
      await addressOf(this, tournament),
      await slugOf(this, competition, tournament),
    );
  },
);

// The competition by its slug in the tournament the scenario names, and the
// tournament by an address the scenario says, which it may have been found at
// before, or never.
When(
  "the reader signed in to the account for {string} asks for the page of {string} of {string} at {string}",
  async function (
    this: SpecWorld,
    address: string,
    competition: string,
    tournament: string,
    at: string,
  ) {
    await askedFor(
      this,
      (await accountFor(this, address)).value,
      at,
      await slugOf(this, competition, tournament),
    );
  },
);

When(
  "the reader signed in to the account for {string} asks for the page at the slug {string} of {string}",
  async function (
    this: SpecWorld,
    address: string,
    slug: string,
    tournament: string,
  ) {
    await askedFor(
      this,
      (await accountFor(this, address)).value,
      await addressOf(this, tournament),
      slug,
    );
  },
);

// A number where the account's id goes, as a request decoded from JSON could
// have, since TypeScript's types are not there once it runs. The request
// refuses it as it is made, before anything is asked.
When(
  "the competition's page is asked for with something that is not text",
  function (this: SpecWorld) {
    this.answer = undefined;
    this.failure = undefined;
    try {
      new CompetitionPage(42 as unknown as string, "", "");
    } catch (failure) {
      this.failure = failure;
    }
  },
);

// The page answered, once it was not refused: a step reading it from a
// refused request would say something of a page nobody was shown.
const page = (world: SpecWorld): CompetitionAsPaged => {
  assert.equal(
    world.failure,
    undefined,
    `The page was refused: ${inspect(world.failure)}`,
  );
  return world.answer as CompetitionAsPaged;
};

Then(
  "the competition's page is of the competition {string} of {string}",
  async function (this: SpecWorld, competition: string, tournament: string) {
    const found = competitionNamed(
      await load(this, tournamentNamed(this, tournament)),
      competition,
    );
    assert.equal(page(this).id, found.reference.id.value);
  },
);

Then(
  "the competition's page is of a competition of the tournament {string}",
  function (this: SpecWorld, tournament: string) {
    assert.equal(
      page(this).tournament,
      tournamentNamed(this, tournament).value,
    );
  },
);

Then(
  "the competition's page is of a competition called {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(page(this).name, name);
  },
);

Then(
  "the competition's page is of a competition found at the slug {string}",
  function (this: SpecWorld, slug: string) {
    assert.equal(page(this).slug, slug);
  },
);

Then(
  "the competition's page is of a competition of the tournament found at {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(page(this).tournamentAddress, address);
  },
);

// Said as the features say a kind, "a Swiss" among them, and answered as the
// application writes one.
Then(
  /^the competition's page is of a (block|knockout|Swiss|test)$/,
  function (this: SpecWorld, kind: string) {
    assert.equal(page(this).kind, kind.toLowerCase());
  },
);

Then(
  /^the competition's page (does not offer|offers) to set the competition's players$/,
  function (this: SpecWorld, offers: string) {
    assert.equal(page(this).canSetPlayers, offers === "offers");
  },
);

Then(
  /^the competition's page is shown to a (manager|scorer)$/,
  function (this: SpecWorld, part: string) {
    assert.equal(page(this).part, part);
  },
);

Then(
  /^the competition's page is of a competition with (no )?games$/,
  function (this: SpecWorld, no: string | null) {
    assert.equal(page(this).hasGames, no === null);
  },
);

Then(
  "the competition's page is of a competition of the world ranking sport {string}",
  function (this: SpecWorld, code: string) {
    assert.equal(page(this).worldRankingSport, code);
  },
);

Then(
  "the competition's page is of a competition of no world ranking sport",
  function (this: SpecWorld) {
    assert.equal(page(this).worldRankingSport, undefined);
  },
);

Then(
  "the competition's page is of a competition usually played to {int} hoops",
  function (this: SpecWorld, hoops: number) {
    assert.equal(page(this).usualMaximumHoops, hoops);
  },
);

Then(
  /^the competition's page is of a competition (not )?played as Advantage$/,
  function (this: SpecWorld, not: string | null) {
    assert.equal(page(this).advantage, not === null);
  },
);
