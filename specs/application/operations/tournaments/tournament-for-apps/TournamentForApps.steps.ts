import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import {
  TournamentForApps,
  type TournamentForAppsRead,
} from "../../../../../src/application/operations/tournaments/TournamentForApps.js";
import type { SpecWorld } from "../../../../support/world.js";
import {
  inHandOf,
  noTournament,
  scenarioOf,
  tournamentNamed,
} from "../aRequest.js";

// The scenarios that say the request came to a website that is not text, kept
// beside the world and not in it, since nothing else asks with one.
const notText = new WeakSet<SpecWorld>();

Given(
  "the request came to a website that is not text",
  function (this: SpecWorld) {
    notText.add(this);
  },
);

// Asked with nobody signed in, of the website the request came to. The query
// is made inside the asking, so that one refused as it is made is kept as a
// refusal, as one refused by its handler is.
const askFor = async (world: SpecWorld, tournament: unknown): Promise<void> => {
  const website = notText.has(world)
    ? 42
    : (scenarioOf(world).website ?? "croquetscores.com");
  world.answer = undefined;
  world.failure = undefined;
  try {
    world.answer = await inHandOf(world).ask(
      new TournamentForApps(website as string, tournament as string),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

// The tournament answered, once it was not refused: a step reading it from a
// refusal would say it has nothing when the truth is that nobody was told.
const answered = (world: SpecWorld): TournamentForAppsRead => {
  assert.equal(
    world.failure,
    undefined,
    `The tournament was refused: ${String(world.failure)}`,
  );
  return world.answer as TournamentForAppsRead;
};

When(
  "an app asks for the tournament {string}",
  async function (this: SpecWorld, name: string) {
    await askFor(this, tournamentNamed(this, name).value);
  },
);

When(
  "an app asks for a tournament there is not",
  async function (this: SpecWorld) {
    await askFor(this, noTournament().value);
  },
);

When(
  "an app asks for the tournament written as {string}",
  async function (this: SpecWorld, written: string) {
    await askFor(this, written);
  },
);

When(
  "an app asks for a tournament that is not text",
  async function (this: SpecWorld) {
    await askFor(this, 42);
  },
);

Then(
  "the tournament answered for the app is called {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(answered(this).name, name);
  },
);

Then(
  "the tournament answered for the app is at the address {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(answered(this).address, address);
  },
);

Then(
  "the tournament answered for the app has the competition {string}",
  function (this: SpecWorld, name: string) {
    const names = answered(this).competitions.map((each) => each.name);
    assert.ok(
      names.includes(name),
      `The competitions answered are ${JSON.stringify(names)}.`,
    );
  },
);

Then(
  "the tournament answered for the app has no competitions",
  function (this: SpecWorld) {
    assert.deepEqual(
      answered(this).competitions.map((each) => each.name),
      [],
    );
  },
);

Then(
  "the tournament answered for the app has the player {string}",
  function (this: SpecWorld, name: string) {
    const names = answered(this).players.map((each) => each.name);
    assert.ok(
      names.includes(name),
      `The players answered are ${JSON.stringify(names)}.`,
    );
  },
);

Then(
  "the tournament answered for the app has the team {string}",
  function (this: SpecWorld, name: string) {
    const names = answered(this).teams.map((each) => each.name);
    assert.ok(
      names.includes(name),
      `The teams answered are ${JSON.stringify(names)}.`,
    );
  },
);
