// What an administrator asks of the website's own interface for the keys, the
// log, the tournaments in unlisted countries and database access
// (administrator.feature), asked as the admin's pages ask: a plain request
// with the session the administrator holds, and the key the scenario chose to
// send where it is about a key being no use.
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { sessionFor } from "../../../support/control.js";
import type { WebWorld } from "../../../support/world.js";
import { answered, keyMade, told } from "../../v1/apiOfApps.js";
import { askedAsCaller, listOf } from "../asCaller.js";

// The administrator the feature's background makes, who is asked for a key's id
// whoever the caller of the change is: a caller who may not read the list could
// not otherwise say which key it means.
const theAdministrator = "admin@example.com";

Then("the website accepts it", function (this: WebWorld) {
  assert.equal(answered(this).status, 204, JSON.stringify(answered(this).body));
});

// What a site whose database access is off says to anybody it does not know
// to be an administrator, which is answered before who they are is asked.
Then(
  "the website says the site is down for maintenance",
  function (this: WebWorld) {
    assert.equal(answered(this).status, 503);
    assert.equal(answered(this).body["error"], "Database.Maintenance");
  },
);

// What a refusal for a broken rule lists, where the website's interface says
// each as `broken`, with the rule's code.
Then(
  "the website names the broken rule {string}",
  function (this: WebWorld, code: string) {
    assert.equal(answered(this).status, 422);
    const { broken } = answered(this).body;
    assert.ok(Array.isArray(broken), "The website listed no broken rules.");
    assert.ok(
      (broken as { code: string }[]).some((each) => each.code === code),
      `The website did not name ${code}: ${JSON.stringify(broken)}`,
    );
  },
);

// ---- Keys

interface KeyListed {
  id: string;
  owner: string;
  label: string;
  mayRead: boolean;
  mayWrite: boolean;
  perMinute: number;
  perDay: number;
}

const keysOf = (world: WebWorld): readonly KeyListed[] =>
  listOf(world, "keys") as readonly KeyListed[];

const keyLabelled = (world: WebWorld, label: string): KeyListed => {
  const found = keysOf(world).find((each) => each.label === label);
  assert.ok(found !== undefined, `No key is labelled "${label}".`);
  return found;
};

When(
  "the website's list of keys is asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, "/api/site/api-keys");
  },
);

Then(
  "the list of keys holds a key labelled {string}",
  function (this: WebWorld, label: string) {
    keyLabelled(this, label);
  },
);

Then("the list of keys is empty", function (this: WebWorld) {
  assert.deepEqual(keysOf(this), []);
});

Then(
  "the list of keys does not hold the key itself",
  function (this: WebWorld) {
    assert.ok(
      !JSON.stringify(answered(this).body).includes(keyMade(this)),
      "The list held the key.",
    );
  },
);

Then(
  "the key labelled {string} is {word} {word}'s",
  function (this: WebWorld, label: string, first: string, last: string) {
    assert.equal(keyLabelled(this, label).owner, `${first} ${last}`);
  },
);

Then(
  /^the key labelled "([^"]*)" (may|may not) (read|write)$/,
  function (this: WebWorld, label: string, may: string, what: string) {
    const key = keyLabelled(this, label);
    assert.equal(what === "read" ? key.mayRead : key.mayWrite, may === "may");
  },
);

Then(
  /^the key labelled "([^"]*)" may make (\d+) requests a (minute|day)$/,
  function (this: WebWorld, label: string, count: string, per: string) {
    const key = keyLabelled(this, label);
    assert.equal(per === "minute" ? key.perMinute : key.perDay, Number(count));
  },
);

// What the administrator is about to say the limits are, kept beside the
// world rather than on it, which every scenario in specs/web shares.
interface Limits {
  perMinute: number | undefined;
  perDay: number | undefined;
}
const limits = new WeakMap<WebWorld, Limits>();
const limitsOf = (world: WebWorld): Limits => {
  let found = limits.get(world);
  if (found === undefined) {
    found = { perMinute: undefined, perDay: undefined };
    limits.set(world, found);
  }
  return found;
};

Given(
  /^the limits to set are (\d+) requests a (minute|day)$/,
  function (this: WebWorld, count: string, per: string) {
    limitsOf(this)[per === "minute" ? "perMinute" : "perDay"] = Number(count);
  },
);

// The id of a key as the administrator's list gives it, which is how the
// website's interface names a key, since an id has a slash in it.
const idOfKeyLabelled = async (
  world: WebWorld,
  label: string,
): Promise<string> => {
  const answer = await fetch(`${world.baseUrl!}/api/site/api-keys`, {
    headers: { cookie: `session=${await sessionFor(theAdministrator)}` },
  });
  assert.equal(answer.status, 200, "The administrator could not list keys.");
  const { keys } = (await answer.json()) as { keys: KeyListed[] };
  const found = keys.find((each) => each.label === label);
  assert.ok(found !== undefined, `No key is labelled "${label}".`);
  return found.id;
};

const changeLimitsOf = async (
  world: WebWorld,
  keyId: string,
): Promise<void> => {
  await told(world, "POST", "/api/site/api-keys/limits", {
    keyId,
    ...limitsOf(world),
  });
};

When(
  "the limits of the key labelled {string} are changed",
  async function (this: WebWorld, label: string) {
    await changeLimitsOf(this, await idOfKeyLabelled(this, label));
  },
);

// A well-formed id of a key that was never made.
When(
  "the limits of a key nobody made are changed",
  async function (this: WebWorld) {
    await changeLimitsOf(this, "api-key/6b1c4f0e-2d57-4c1e-9a53-0c1f6a7d8e90");
  },
);

// ---- The log

interface LogEntryListed {
  message: string;
  severity: string;
  writtenAt: string;
}

const entriesOf = (world: WebWorld): readonly LogEntryListed[] =>
  listOf(world, "entries") as readonly LogEntryListed[];

const entryCalled = (world: WebWorld, message: string): LogEntryListed => {
  const found = entriesOf(world).find((each) => each.message === message);
  assert.ok(found !== undefined, `The log does not list "${message}".`);
  return found;
};

interface LogAsked {
  severity: string | undefined;
  text: string | undefined;
}
const logsAsked = new WeakMap<WebWorld, LogAsked>();
const logAskedOf = (world: WebWorld): LogAsked => {
  let found = logsAsked.get(world);
  if (found === undefined) {
    found = { severity: undefined, text: undefined };
    logsAsked.set(world, found);
  }
  return found;
};

Given(
  "the log is to be read at the severity {string}",
  function (this: WebWorld, severity: string) {
    logAskedOf(this).severity = severity;
  },
);

Given(
  "the log is to be read for entries mentioning {string}",
  function (this: WebWorld, text: string) {
    logAskedOf(this).text = text;
  },
);

When("the website's log is read", async function (this: WebWorld) {
  const { severity, text } = logAskedOf(this);
  const narrowed = new URLSearchParams({
    ...(severity === undefined ? {} : { severity }),
    ...(text === undefined ? {} : { text }),
  }).toString();
  await askedAsCaller(
    this,
    `/api/site/logs${narrowed === "" ? "" : `?${narrowed}`}`,
  );
});

Then(
  "the log lists the entry {string}",
  function (this: WebWorld, message: string) {
    entryCalled(this, message);
  },
);

Then(
  "the log does not list the entry {string}",
  function (this: WebWorld, message: string) {
    assert.ok(
      !entriesOf(this).some((each) => each.message === message),
      `The log lists "${message}".`,
    );
  },
);

Then(
  "the log says the entry {string} was at the severity {string}",
  function (this: WebWorld, message: string, severity: string) {
    assert.equal(entryCalled(this, message).severity, severity);
  },
);

// Compared as moments, since how the site writes the milliseconds is not what
// the scenario is about.
Then(
  "the log says the entry {string} was written at {string}",
  function (this: WebWorld, message: string, moment: string) {
    assert.equal(
      new Date(entryCalled(this, message).writtenAt).getTime(),
      new Date(moment).getTime(),
    );
  },
);

Then(
  "the log lists the entry {string} before the entry {string}",
  function (this: WebWorld, first: string, second: string) {
    const messages = entriesOf(this).map((each) => each.message);
    const one = messages.indexOf(first);
    const other = messages.indexOf(second);
    assert.ok(
      one >= 0 && other >= 0,
      `Both were not listed: ${messages.join(", ")}`,
    );
    assert.ok(one < other, `"${first}" is not before "${second}".`);
  },
);

When("the log is pruned", async function (this: WebWorld) {
  await told(this, "POST", "/api/site/logs/prune");
});

Then(
  "the website says {int} entries were removed",
  function (this: WebWorld, count: number) {
    assert.equal(answered(this).body["removed"], count);
  },
);

// ---- The tournaments in unlisted countries

interface TournamentListed {
  name: string;
  countryName: string;
}

const tournamentsOf = (world: WebWorld): readonly TournamentListed[] =>
  listOf(world, "tournaments") as readonly TournamentListed[];

When(
  "the website's list of tournaments in unlisted countries is asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, "/api/site/countries");
  },
);

Then(
  "that list holds the tournament {string}",
  function (this: WebWorld, name: string) {
    assert.ok(
      tournamentsOf(this).some((each) => each.name === name),
      `The list does not hold "${name}".`,
    );
  },
);

Then(
  "that list does not hold the tournament {string}",
  function (this: WebWorld, name: string) {
    assert.ok(
      !tournamentsOf(this).some((each) => each.name === name),
      `The list holds "${name}".`,
    );
  },
);

Then(
  "the country of the tournament {string} is said to be {string}",
  function (this: WebWorld, name: string, country: string) {
    const found = tournamentsOf(this).find((each) => each.name === name);
    assert.ok(found !== undefined, `The list does not hold "${name}".`);
    assert.equal(found.countryName, country);
  },
);

// ---- Database access

When(
  "the status of database access is asked of the website",
  async function (this: WebWorld) {
    await askedAsCaller(this, "/api/site/database-access");
  },
);

Then(
  /^the website says database access is (on|off)$/,
  function (this: WebWorld, which: string) {
    assert.equal(
      answered(this).status,
      200,
      JSON.stringify(answered(this).body),
    );
    assert.equal(answered(this).body["off"], which === "off");
  },
);

Then(
  "the website says {int} minutes are expected",
  function (this: WebWorld, minutes: number) {
    assert.equal(answered(this).body["minutes"], minutes);
  },
);

Then(
  "the website says the words readers are told are {string}",
  function (this: WebWorld, words: string) {
    assert.equal(answered(this).body["words"], words);
  },
);

Then(
  "the website says no words are told to readers",
  function (this: WebWorld) {
    assert.equal(answered(this).body["words"], undefined);
  },
);

// What the administrator is about to say, kept beside the world as the limits
// are. Words not said are left out of what is sent, which is not the same as
// words said empty.
interface Said {
  minutes: number | undefined;
  words: string | undefined;
}
const saids = new WeakMap<WebWorld, Said>();
const saidOf = (world: WebWorld): Said => {
  let found = saids.get(world);
  if (found === undefined) {
    found = { minutes: undefined, words: undefined };
    saids.set(world, found);
  }
  return found;
};

Given(
  /^the minutes to say are (-?[\d.]+)$/,
  function (this: WebWorld, minutes: string) {
    saidOf(this).minutes = Number(minutes);
  },
);

Given(
  "the words to say are {string}",
  function (this: WebWorld, words: string) {
    saidOf(this).words = words;
  },
);

Given(
  "the words to say are {int} characters long",
  function (this: WebWorld, count: number) {
    saidOf(this).words = "w".repeat(count);
  },
);

const sayToTheWebsite = async (
  world: WebWorld,
  what: string,
): Promise<void> => {
  const { minutes, words } = saidOf(world);
  await told(world, "POST", `/api/site/database-access/${what}`, {
    ...(minutes === undefined ? {} : { minutes }),
    ...(words === undefined ? {} : { words }),
  });
};

When(
  /^database access is (turned off|turned on) through the website$/,
  async function (this: WebWorld, change: string) {
    await sayToTheWebsite(this, change === "turned off" ? "off" : "on");
  },
);

When(
  "the expected return is moved through the website",
  async function (this: WebWorld) {
    await sayToTheWebsite(this, "change");
  },
);
