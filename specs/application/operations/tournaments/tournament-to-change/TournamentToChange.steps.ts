import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import {
  type ChangingTournament,
  TournamentToChange,
} from "../../../../../src/application/operations/tournaments/TournamentToChange.js";
import { UpdateTournament } from "../../../../../src/application/operations/tournaments/UpdateTournament.js";
import type { SpecWorld } from "../../../../support/world.js";
import {
  accountFor,
  ask,
  assertDone,
  heldAccount,
  load,
  momentOf,
  send,
  tournamentNamed,
  updateOf,
} from "../aRequest.js";
import { update } from "../requests.js";

// The tournament answered, or a failure that says how it was refused, so that
// a scenario that expected an answer says why there was none.
const answered = (world: SpecWorld): ChangingTournament => {
  assert.equal(
    world.failure,
    undefined,
    `It was refused: ${String(world.failure)}`,
  );
  return world.answer as ChangingTournament;
};

// An update said before the scenario's own request, as the update steps of
// the tournament's own features say it, and done.
Given(
  "{string} has updated the tournament {string}",
  async function (this: SpecWorld, address: string, name: string) {
    await update(
      this,
      (await accountFor(this, address)).value,
      tournamentNamed(this, name),
    );
    assertDone(this);
  },
);

// Everything the tournament is, said again, drawing a level test, which no
// update step of the tournament's says, since what an update says of it is
// what the tournament already does.
Given(
  "{string} has had the tournament {string} draw a level test",
  async function (this: SpecWorld, address: string, name: string) {
    const id = tournamentNamed(this, name);
    await send(
      this,
      new UpdateTournament(
        (await accountFor(this, address)).value,
        id.value,
        { ...updateOf(this, await load(this, id)), levelTestsDrawn: true },
        momentOf(this),
      ),
      id,
    );
    assertDone(this);
  },
);

When(
  "the reader signed in to the account for {string} asks to change the tournament at {string}",
  async function (this: SpecWorld, address: string, at: string) {
    await ask(
      this,
      new TournamentToChange((await accountFor(this, address)).value, at),
    );
  },
);

When(
  "the reader signed in to that account asks to change the tournament at {string}",
  async function (this: SpecWorld, at: string) {
    await ask(this, new TournamentToChange(heldAccount(this), at));
  },
);

Then(
  "the tournament to change is {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(answered(this).id, tournamentNamed(this, name).value);
  },
);

Then(
  "the tournament to change is found at {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(answered(this).address, address);
  },
);

Then(
  "the tournament to change is called {string}",
  function (this: SpecWorld, name: string) {
    assert.equal(answered(this).name, name);
  },
);

Then(
  "the tournament to change starts on {string}",
  function (this: SpecWorld, day: string) {
    assert.equal(answered(this).starts, day);
  },
);

Then(
  "the tournament to change finishes on {string}",
  function (this: SpecWorld, day: string) {
    assert.equal(answered(this).finishes, day);
  },
);

Then(
  "the tournament to change is played in the format {string}",
  function (this: SpecWorld, format: string) {
    assert.equal(answered(this).format, format);
  },
);

Then(
  "a test of the tournament to change may be put in a group",
  function (this: SpecWorld) {
    assert.equal(answered(this).hasGroups, true);
  },
);

Then(
  "a test of the tournament to change may not be put in a group",
  function (this: SpecWorld) {
    assert.equal(answered(this).hasGroups, false);
  },
);

Then(
  "the tournament to change is played in the sport {string}",
  function (this: SpecWorld, sport: string) {
    assert.equal(answered(this).sport, sport);
  },
);

Then(
  "the tournament to change is played in the country {string}",
  function (this: SpecWorld, country: string) {
    assert.equal(answered(this).country, country);
  },
);

Then(
  "the tournament to change is played in the region {string}",
  function (this: SpecWorld, region: string) {
    assert.equal(answered(this).region, region);
  },
);

Then(
  "the tournament to change is played in no region",
  function (this: SpecWorld) {
    assert.equal(answered(this).region, undefined);
  },
);

Then(
  "the tournament to change has the subtitle {string}",
  function (this: SpecWorld, subtitle: string) {
    assert.equal(answered(this).subtitle, subtitle);
  },
);

Then("the tournament to change has no subtitle", function (this: SpecWorld) {
  assert.equal(answered(this).subtitle, undefined);
});

Then("the tournament to change draws a level test", function (this: SpecWorld) {
  assert.equal(answered(this).levelTestsDrawn, true);
});

Then(
  "the tournament to change draws no level test",
  function (this: SpecWorld) {
    assert.equal(answered(this).levelTestsDrawn, false);
  },
);

Then(
  /^the tournament to change is (not )?(national|international)$/,
  // Cucumber passes a group that matched nothing as null, not as undefined.
  function (this: SpecWorld, not: string | null, kind: string) {
    const tournament = answered(this);
    assert.equal(
      kind === "national" ? tournament.national : tournament.international,
      not === null,
    );
  },
);
