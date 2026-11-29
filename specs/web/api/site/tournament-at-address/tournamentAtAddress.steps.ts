// What a reader asks of the website's own interface for a tournament, a
// competition or a team found by an address, and for changing a tournament
// (tournamentAtAddress.feature).
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../../support/world.js";
import { answered, told } from "../../v1/apiOfApps.js";
import { askedAsCaller, listOf } from "../asCaller.js";

const at = (address: string): string => `/api/site/tournaments/at/${address}`;

// ---- Asking

When(
  "the form to change the tournament at {string} is asked for",
  async function (this: WebWorld, address: string) {
    await askedAsCaller(this, at(address));
  },
);

When(
  "the page of the tournament at {string} is asked for",
  async function (this: WebWorld, address: string) {
    await askedAsCaller(this, `${at(address)}/page`);
  },
);

When(
  "the events of the tournament at {string} are asked for",
  async function (this: WebWorld, address: string) {
    await askedAsCaller(this, `${at(address)}/events`);
  },
);

When(
  "the page of the competition {string} of the tournament at {string} is asked for",
  async function (this: WebWorld, slug: string, address: string) {
    await askedAsCaller(this, `${at(address)}/competitions/${slug}/page`);
  },
);

When(
  "the page of the team {string} of the tournament at {string} is asked for",
  async function (this: WebWorld, slug: string, address: string) {
    await askedAsCaller(this, `${at(address)}/teams/${slug}/page`);
  },
);

// ---- What is answered

// What a feature calls a thing the answer says, and what the answer calls it.
const said: Readonly<Record<string, string>> = {
  name: "name",
  address: "address",
  sport: "sport",
  country: "country",
  kind: "kind",
  slug: "slug",
  "starting day": "starts",
  "finishing day": "finishes",
  "short name": "shortName",
  "reader's part": "part",
  "tournament's address": "tournamentAddress",
};

Then(
  /^the website says the (name|address|sport|country|kind|slug|starting day|finishing day|short name|reader's part|tournament's address) is "([^"]*)"$/,
  function (this: WebWorld, what: string, value: string) {
    assert.equal(
      answered(this).status,
      200,
      JSON.stringify(answered(this).body),
    );
    assert.equal(answered(this).body[said[what]!], value);
  },
);

const flag = (world: WebWorld, field: string): unknown => {
  assert.equal(
    answered(world).status,
    200,
    JSON.stringify(answered(world).body),
  );
  return answered(world).body[field];
};

Then(
  /^the website says it is (not )?played by teams$/,
  function (this: WebWorld, not: string | null) {
    assert.equal(
      flag(this, "playedByTeams"),
      not === null,
      JSON.stringify(answered(this).body),
    );
  },
);

Then(
  /^the website says the reader may( not)? delete it$/,
  function (this: WebWorld, not: string | null) {
    assert.equal(
      flag(this, "mayDelete"),
      not === null,
      JSON.stringify(answered(this).body),
    );
  },
);

Then(
  /^the website says it is (not )?played as Advantage$/,
  function (this: WebWorld, not: string | null) {
    assert.equal(
      flag(this, "advantage"),
      not === null,
      JSON.stringify(answered(this).body),
    );
  },
);

Then(
  /^the website says the competition has (no )?games$/,
  function (this: WebWorld, none: string | null) {
    assert.equal(
      flag(this, "hasGames"),
      none === null,
      JSON.stringify(answered(this).body),
    );
  },
);

Then(
  /^the website says the reader (does not manage|manages) the tournament$/,
  function (this: WebWorld, which: string) {
    assert.equal(
      flag(this, "manages"),
      which === "manages",
      JSON.stringify(answered(this).body),
    );
  },
);

// ---- The events

interface EventKept {
  kind: string;
}

const eventsOf = (world: WebWorld): readonly EventKept[] =>
  listOf(world, "events") as readonly EventKept[];

Then(
  "the first event is of the kind {string}",
  function (this: WebWorld, kind: string) {
    assert.equal(eventsOf(this)[0]?.kind, kind);
  },
);

Then(
  "the event of the kind {string} comes after the event of the kind {string}",
  function (this: WebWorld, later: string, earlier: string) {
    const kinds = eventsOf(this).map((each) => each.kind);
    const one = kinds.indexOf(earlier);
    const other = kinds.indexOf(later);
    assert.ok(
      one >= 0 && other >= 0,
      `Both are not there: ${kinds.join(", ")}`,
    );
    assert.ok(one < other, `"${later}" is not after "${earlier}".`);
  },
);

// ---- Changing a tournament

// What the manager says is different, kept beside the world rather than on it,
// which every scenario in specs/web shares.
const changes = new WeakMap<WebWorld, Record<string, string>>();

const asChanged: Readonly<Record<string, string>> = {
  name: "name",
  sport: "sport",
  country: "country",
  "starting day": "starts",
  "finishing day": "finishes",
};

Given(
  /^the change is to the (name|sport|country|starting day|finishing day) "([^"]*)"$/,
  function (this: WebWorld, what: string, value: string) {
    changes.set(this, { ...changes.get(this), [asChanged[what]!]: value });
  },
);

// What the form sends is everything the tournament is, said again, so the
// whole of what the background made is said here and what the scenario changed
// is put over it.
const asMade = {
  name: "Spring Open",
  starts: "2026-10-03",
  finishes: "2026-10-05",
  format: "Standard",
  sport: "ac",
  country: "au",
  region: "vic",
  levelTestsDrawn: false,
  national: false,
  international: false,
};

When(
  "the tournament at {string} is changed",
  async function (this: WebWorld, address: string) {
    await told(this, "PUT", at(address), { ...asMade, ...changes.get(this) });
  },
);
