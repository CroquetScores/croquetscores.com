import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import {
  CompetitionOfTournamentForApps,
  type CompetitionToTell,
} from "../../../../../src/application/operations/tournaments/CompetitionOfTournamentForApps.js";
import { CompetitionId } from "../../../../../src/domain/aggregates/tournaments/primitives/CompetitionId.js";
import type { SpecWorld } from "../../../../support/world.js";
import { ask, noTournament, scenarioOf, tournamentNamed } from "../aRequest.js";
import { competitionIn } from "../requests.js";

// What each scenario has said it will ask about, kept beside the world and
// not in it, since nothing else asks for a competition this way. Each is
// `unknown` so that a scenario can say something that is not text, which the
// query is made to refuse; the website is the one the request came to, as
// every request about a tournament says it.
interface Asked {
  website?: unknown;
  tournament?: unknown;
  competition?: unknown;
}

const asked = new WeakMap<SpecWorld, Asked>();

const askedOf = (world: SpecWorld): Asked => {
  const held = asked.get(world) ?? {};
  asked.set(world, held);
  return held;
};

Given(
  "the tournament asked about is {string}",
  function (this: SpecWorld, name: string) {
    askedOf(this).tournament = tournamentNamed(this, name).value;
  },
);

Given(
  "the tournament asked about is one there is not",
  function (this: SpecWorld) {
    askedOf(this).tournament = noTournament().value;
  },
);

Given(
  "the tournament asked about has the id {string}",
  function (this: SpecWorld, id: string) {
    askedOf(this).tournament = id;
  },
);

Given("the tournament asked about is not text", function (this: SpecWorld) {
  askedOf(this).tournament = 42;
});

// Found in the tournament it is said to be of, which need not be the one
// asked about, so that a competition of another tournament can be asked for.
Given(
  "the competition asked about is {string} of {string}",
  async function (this: SpecWorld, name: string, tournament: string) {
    askedOf(this).competition = (
      await competitionIn(this, tournamentNamed(this, tournament), name)
    ).value;
  },
);

Given(
  "the competition asked about is one there is not",
  function (this: SpecWorld) {
    askedOf(this).competition = CompetitionId.create().value;
  },
);

Given(
  "the competition asked about has the id {string}",
  function (this: SpecWorld, id: string) {
    askedOf(this).competition = id;
  },
);

Given("the competition asked about is not text", function (this: SpecWorld) {
  askedOf(this).competition = 42;
});

Given(
  "the request came to a website that is not text",
  function (this: SpecWorld) {
    askedOf(this).website = 42;
  },
);

// Asked with nobody signed in. The query is made inside the asking, since
// what is not text is refused as it is made.
When("the competition is asked for", async function (this: SpecWorld) {
  const { website, tournament, competition } = askedOf(this);
  this.answer = undefined;
  this.failure = undefined;
  try {
    await ask(
      this,
      new CompetitionOfTournamentForApps(
        (website ?? scenarioOf(this).website ?? "croquetscores.com") as string,
        tournament as string,
        competition as string,
      ),
    );
  } catch (failure) {
    this.failure = failure;
  }
});

const answered = (world: SpecWorld): CompetitionToTell => {
  assert.equal(
    world.failure,
    undefined,
    `It was refused: ${String(world.failure)}`,
  );
  return world.answer as CompetitionToTell;
};

Then(
  "the competition answered has the id of the competition {string} of {string}",
  async function (this: SpecWorld, name: string, tournament: string) {
    const id = await competitionIn(
      this,
      tournamentNamed(this, tournament),
      name,
    );
    assert.equal(answered(this).competition.id, id.value);
  },
);

Then(
  "the competition answered is called {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(answered(this).competition.name, name);
  },
);

Then(
  "the competition answered is a {word}",
  function (this: SpecWorld, kind: string) {
    assert.equal(answered(this).competition.kind, kind);
  },
);

Then(
  "the competition answered is at the address {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(answered(this).address, address);
  },
);

Then(
  "the competition answered was last changed at {string}",
  function (this: SpecWorld, moment: string) {
    assert.equal(
      answered(this).competition.changedAt.toISOString(),
      new Date(moment).toISOString(),
    );
  },
);
