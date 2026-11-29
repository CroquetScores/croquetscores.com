// What a reader asks of the website's own interface for the tournaments they
// look after, the years they have them in, and the names the website's
// tournaments are called by (myTournaments.feature).
import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../../support/world.js";
import { answered } from "../../v1/apiOfApps.js";
import { askedAsCaller, listOf } from "../asCaller.js";

interface TournamentListed {
  name: string;
  address: string;
  starts: string;
  finishes: string;
  archived: boolean;
  part: string;
}

const tournamentsOf = (world: WebWorld): readonly TournamentListed[] =>
  listOf(world, "tournaments") as readonly TournamentListed[];

const tournamentCalled = (world: WebWorld, name: string): TournamentListed => {
  const found = tournamentsOf(world).find((each) => each.name === name);
  assert.ok(found !== undefined, `"${name}" is not listed.`);
  return found;
};

When(
  "the website's list of my tournaments in {int} is asked for",
  async function (this: WebWorld, year: number) {
    await askedAsCaller(this, `/api/site/my/tournaments?year=${String(year)}`);
  },
);

// Said as text, for a year that is not a number.
When(
  "the website's list of my tournaments in {string} is asked for",
  async function (this: WebWorld, year: string) {
    await askedAsCaller(
      this,
      `/api/site/my/tournaments?year=${encodeURIComponent(year)}`,
    );
  },
);

When(
  "the website's list of my tournaments is asked for with no year",
  async function (this: WebWorld) {
    await askedAsCaller(this, "/api/site/my/tournaments");
  },
);

Then(
  "my tournaments hold the tournament {string}",
  function (this: WebWorld, name: string) {
    tournamentCalled(this, name);
  },
);

Then(
  "my tournaments do not hold the tournament {string}",
  function (this: WebWorld, name: string) {
    assert.ok(
      !tournamentsOf(this).some((each) => each.name === name),
      `"${name}" is listed.`,
    );
  },
);

Then("my tournaments are none", function (this: WebWorld) {
  assert.deepEqual(tournamentsOf(this), []);
});

Then(
  "my tournaments hold the tournament {string} before the tournament {string}",
  function (this: WebWorld, first: string, second: string) {
    const names = tournamentsOf(this).map((each) => each.name);
    const one = names.indexOf(first);
    const other = names.indexOf(second);
    assert.ok(
      one >= 0 && other >= 0,
      `Both are not listed: ${names.join(", ")}`,
    );
    assert.ok(one < other, `"${first}" is not before "${second}".`);
  },
);

Then(
  "the reader's part in the tournament {string} is {string}",
  function (this: WebWorld, name: string, part: string) {
    assert.equal(tournamentCalled(this, name).part, part);
  },
);

Then(
  "the address of the tournament {string} is {string}",
  function (this: WebWorld, name: string, address: string) {
    assert.equal(tournamentCalled(this, name).address, address);
  },
);

Then(
  "my tournaments say the tournament {string} starts on {string}",
  function (this: WebWorld, name: string, day: string) {
    assert.equal(tournamentCalled(this, name).starts, day);
  },
);

Then(
  "my tournaments say the tournament {string} finishes on {string}",
  function (this: WebWorld, name: string, day: string) {
    assert.equal(tournamentCalled(this, name).finishes, day);
  },
);

Then(
  "my tournaments say the tournament {string} is archived",
  function (this: WebWorld, name: string) {
    assert.equal(tournamentCalled(this, name).archived, true);
  },
);

Then(
  "the website says the reader is no administrator",
  function (this: WebWorld) {
    assert.equal(answered(this).body["administrator"], false);
  },
);

Then(
  "the website says the reader is an administrator",
  function (this: WebWorld) {
    assert.equal(answered(this).body["administrator"], true);
  },
);

// What the website says of a year it cannot read, which is a request it could
// not understand and not a rule broken, so it has no code of its own.
Then("the website says the year cannot be read", function (this: WebWorld) {
  assert.equal(answered(this).status, 400);
  assert.equal(answered(this).body["error"], "YearUnreadable");
});

// ---- The years

When(
  "the website's list of my years is asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, "/api/site/my/tournament-years");
  },
);

Then(
  /^my years are (none|\d{4}(?: then \d{4})*)$/,
  function (this: WebWorld, said: string) {
    assert.deepEqual(
      listOf(this, "years"),
      said === "none" ? [] : said.split(" then ").map(Number),
    );
  },
);

// ---- The names

When(
  "the website's tournament names are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, "/api/site/tournaments/names");
  },
);

Then(
  "the tournament names hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(listOf(this, "names").includes(name), `"${name}" is not there.`);
  },
);

Then(
  "the tournament names do not hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(!listOf(this, "names").includes(name), `"${name}" is there.`);
  },
);

Then("the tournament names are none", function (this: WebWorld) {
  assert.deepEqual(listOf(this, "names"), []);
});
