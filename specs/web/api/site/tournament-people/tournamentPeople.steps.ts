// What a manager asks of the website's own interface for who scores and who
// manages a tournament (tournamentPeople.feature).
import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../../support/world.js";
import { answered } from "../../v1/apiOfApps.js";
import { bare } from "../../v1/permissions/permissions.steps.js";
import { askedAsCaller, listOf } from "../asCaller.js";

// An id of the right kind that nothing was ever made with.
const nobody = "00000000-0000-4000-8000-000000000001";

interface PersonListed {
  name: string;
  isReader?: boolean;
  emailAddress?: string;
}

// ---- The scorers

const scorersOf = (world: WebWorld): readonly PersonListed[] =>
  listOf(world, "scorers") as readonly PersonListed[];

When(
  "the scorers of {string} are asked for",
  async function (this: WebWorld, tournament: string) {
    await askedAsCaller(
      this,
      `/api/site/tournaments/${bare(this, tournament)}/scorers`,
    );
  },
);

When(
  "the scorers of a tournament that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, `/api/site/tournaments/${nobody}/scorers`);
  },
);

Then(
  "the scorers listed hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(
      scorersOf(this).some((each) => each.name === name),
      `"${name}" is not listed.`,
    );
  },
);

Then(
  "the scorers listed do not hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(!scorersOf(this).some((each) => each.name === name));
  },
);

Then(
  "the scorers listed hold {string} before {string}",
  function (this: WebWorld, first: string, second: string) {
    const names = scorersOf(this).map((each) => each.name);
    assert.ok(names.includes(first) && names.includes(second));
    assert.ok(names.indexOf(first) < names.indexOf(second));
  },
);

// ---- The managers

const managersOf = (world: WebWorld): readonly PersonListed[] =>
  listOf(world, "managers") as readonly PersonListed[];

const managerListed = (world: WebWorld, name: string): PersonListed => {
  const found = managersOf(world).find((each) => each.name === name);
  assert.ok(found !== undefined, `"${name}" is not listed.`);
  return found;
};

When(
  "the managers of {string} are asked for",
  async function (this: WebWorld, tournament: string) {
    await askedAsCaller(
      this,
      `/api/site/tournaments/${bare(this, tournament)}/managers`,
    );
  },
);

When(
  "the managers of a tournament that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, `/api/site/tournaments/${nobody}/managers`);
  },
);

Then(
  "the managers listed hold {string}",
  function (this: WebWorld, name: string) {
    managerListed(this, name);
  },
);

Then(
  "the managers listed do not hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(!managersOf(this).some((each) => each.name === name));
  },
);

Then(
  "the managers listed hold {string} before {string}",
  function (this: WebWorld, first: string, second: string) {
    const names = managersOf(this).map((each) => each.name);
    assert.ok(names.includes(first) && names.includes(second));
    assert.ok(names.indexOf(first) < names.indexOf(second));
  },
);

Then(
  /^the manager "([^"]*)" listed is (not )?the reader$/,
  function (this: WebWorld, name: string, not: string | null) {
    assert.equal(managerListed(this, name).isReader, not === null);
  },
);

Then(
  /^the website says the reader may( not)? change the managers$/,
  function (this: WebWorld, not: string | null) {
    assert.equal(answered(this).body["mayChange"], not === null);
  },
);

Then(
  "the manager {string} listed has no email address said",
  function (this: WebWorld, name: string) {
    assert.equal(managerListed(this, name).emailAddress, undefined);
  },
);

Then(
  "the manager {string} listed has the email address {string}",
  function (this: WebWorld, name: string, emailAddress: string) {
    assert.equal(managerListed(this, name).emailAddress, emailAddress);
  },
);
