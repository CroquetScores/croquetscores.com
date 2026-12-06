import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { inspect } from "node:util";

import {
  type TeamAsPaged,
  TeamPage,
} from "../../../../../src/application/operations/tournaments/TeamPage.js";
import type { SpecWorld } from "../../../../support/world.js";
import { inHandOf, load, scenarioOf, tournamentNamed } from "../aRequest.js";
import { readerOf } from "../teamRequests.js";

// What the scenarios here do and say of a team's page in the admin
// (`TeamPage.feature`). The page is asked for as the browser's address names
// it: the tournament's address, then the team's slug.

const READER = String.raw`^the reader signed in to the account for "([^"]*)"`;

// Kept rather than thrown, as `ask` keeps it, and the query made inside the
// same catch, since a query that is not text is refused as it is made.
const asked = async (
  world: SpecWorld,
  account: unknown,
  address: unknown,
  slug: unknown,
): Promise<void> => {
  world.answer = undefined;
  world.failure = undefined;
  try {
    world.answer = await inHandOf(world).ask(
      new TeamPage(account as string, address as string, slug as string),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

// The slug of the team called `team` in the tournament called `name`, which
// must have one: a name mistyped in a scenario would otherwise ask about a team
// there is not, and pass wherever that is refused.
const slugOf = async (
  world: SpecWorld,
  name: string,
  team: string,
): Promise<string> => {
  const found = (await load(world, tournamentNamed(world, name))).teams.find(
    (each) => each.name.toString() === team,
  );
  assert.ok(found !== undefined, `${name} has no team called ${team}.`);
  return found.slug.toString();
};

// A slug no team of any tournament is found at.
const NO_TEAM = "nobody-here";

// Where the tournament called `name` is found now.
const addressOf = async (world: SpecWorld, name: string): Promise<string> =>
  (await load(world, tournamentNamed(world, name))).address.toString();

When(
  new RegExp(`${READER} asks for the page of the team "([^"]*)" of "([^"]*)"$`),
  async function (this: SpecWorld, reader: string, team: string, name: string) {
    await asked(
      this,
      await readerOf(this, reader),
      await addressOf(this, name),
      await slugOf(this, name, team),
    );
  },
);

When(
  new RegExp(`${READER} asks for the page of a team "([^"]*)" does not have$`),
  async function (this: SpecWorld, reader: string, name: string) {
    await asked(
      this,
      await readerOf(this, reader),
      await addressOf(this, name),
      NO_TEAM,
    );
  },
);

// The name of the only tournament the scenario made.
const onlyTournament = (world: SpecWorld): string => {
  const names = [...scenarioOf(world).byName.keys()];
  assert.equal(names.length, 1, `The tournaments made are ${names.join()}.`);
  return names[0] ?? "";
};

// The team's slug is the one it has in the tournament the scenario made,
// whatever the address leads to, so that the address alone is what is asked
// about.
When(
  new RegExp(`${READER} asks for the page of the team "([^"]*)" at "([^"]*)"$`),
  async function (
    this: SpecWorld,
    reader: string,
    team: string,
    address: string,
  ) {
    await asked(
      this,
      await readerOf(this, reader),
      address,
      await slugOf(this, onlyTournament(this), team),
    );
  },
);

When(
  "the page of a team is asked for by something that is not text",
  async function (this: SpecWorld) {
    await asked(this, 42, "2026/ac/spring-tests", "australia");
  },
);

const page = (world: SpecWorld): TeamAsPaged => {
  assert.ok(
    world.answer !== undefined,
    `Nothing was answered: ${inspect(world.failure)}`,
  );
  return world.answer as TeamAsPaged;
};

Then(
  "the team page is of the team {string} of {string}",
  async function (this: SpecWorld, team: string, name: string) {
    const found = (await load(this, tournamentNamed(this, name))).teams.find(
      (each) => each.name.toString() === team,
    );
    assert.equal(page(this).id, found?.id.value);
  },
);

Then(
  "the team page is of a team in {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(page(this).tournament, tournamentNamed(this, name).value);
  },
);

Then(
  "the team page is of the team called {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(page(this).name, name);
  },
);

Then(
  "the team page is of a team known for short as {string}",
  function (this: SpecWorld, shortName: string) {
    assert.equal(page(this).shortName, shortName);
  },
);

Then(
  "the team page is of a team flying the flag {string}",
  function (this: SpecWorld, flag: string) {
    assert.equal(page(this).flag, flag);
  },
);

Then("the team page is of a team flying no flag", function (this: SpecWorld) {
  assert.equal(page(this).flag, undefined);
});

Then(
  "the team page is of the team found at {string}",
  function (this: SpecWorld, slug: string) {
    assert.equal(page(this).slug, slug);
  },
);

Then(
  "the team page is of a team whose tournament is found at {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(page(this).tournamentAddress, address);
  },
);

Then(
  "the team page asks for world ranking names in the sport {string}",
  function (this: SpecWorld, sport: string) {
    assert.equal(page(this).worldRankingSport, sport);
  },
);

Then(
  "the team page asks for no world ranking names",
  function (this: SpecWorld) {
    assert.equal(page(this).worldRankingSport, undefined);
  },
);

Then(
  "the team page says the reader manages the tournament",
  function (this: SpecWorld) {
    assert.equal(page(this).manages, true);
  },
);

Then(
  "the team page says the reader does not manage the tournament",
  function (this: SpecWorld) {
    assert.equal(page(this).manages, false);
  },
);
