import { After, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import {
  loadConfig,
  type Config,
} from "../../../src/infrastructure/config/Config.js";
import type { SpecWorld } from "../../support/world.js";

// What a scenario has set, and what starting made of it. Kept here rather than
// on the world, which may name nothing from infrastructure.
interface Starting {
  settings: Record<string, string>;
  config?: Config;
  refusal?: unknown;
}

const startings = new WeakMap<SpecWorld, Starting>();

// Everything the loader insists on before it will answer at all, none of it
// reached: nothing here opens a database, serves a page or sends an email.
const startingOf = (world: SpecWorld): Starting => {
  let starting = startings.get(world);
  if (starting === undefined) {
    starting = {
      settings: {
        DATABASE_URL: "postgres://nobody@localhost:5432/nothing",
        SESSION_COOKIE_SECRET: "not a secret",
        TOKEN_SIGNING_KEY: "not a key",
        ACCOUNT_ENCRYPTION_KEY: "not a key",
        ACCOUNT_EMAIL_ADDRESS_HASH_KEY: "not a key",
        ADMINISTRATOR_EMAIL_FROM_NAME: "Nobody",
      },
    };
    startings.set(world, starting);
  }
  return starting;
};

Given("a mail server is set", function (this: SpecWorld) {
  Object.assign(startingOf(this).settings, {
    SMTP_HOST: "smtp.example.com",
    SMTP_PORT: "587",
    SMTP_USER_NAME: "nobody",
    SMTP_PASSWORD: "not a password",
  });
});

Given("there is no mail server", function (this: SpecWorld) {
  const { settings } = startingOf(this);
  for (const key of [
    "SMTP_HOST",
    "SMTP_PORT",
    "SMTP_USER_NAME",
    "SMTP_PASSWORD",
  ])
    delete settings[key];
});

Given(
  "the administrator's email address is {string}",
  function (this: SpecWorld, address: string) {
    startingOf(this).settings["ADMINISTRATOR_EMAIL_ADDRESS"] = address;
  },
);

Given("there is no administrator's email address", function (this: SpecWorld) {
  delete startingOf(this).settings["ADMINISTRATOR_EMAIL_ADDRESS"];
});

Given("nobody is named as an emergency contact", function (this: SpecWorld) {
  delete startingOf(this).settings["EMERGENCY_CONTACT_EMAIL_ADDRESSES"];
});

Given(
  "the emergency contacts' email addresses are {string}",
  function (this: SpecWorld, addresses: string) {
    startingOf(this).settings["EMERGENCY_CONTACT_EMAIL_ADDRESSES"] = addresses;
  },
);

When("the settings are loaded", function (this: SpecWorld) {
  const starting = startingOf(this);
  try {
    starting.config = loadConfig(starting.settings);
    starting.refusal = undefined;
  } catch (refusal) {
    starting.refusal = refusal;
  }
});

Then("they are accepted", function (this: SpecWorld) {
  assert.equal(startingOf(this).refusal, undefined);
});

const emergencyContactsOf = (world: SpecWorld): readonly string[] => {
  const { config } = startingOf(world);
  assert.ok(config !== undefined, "The settings were not accepted.");
  return config.emergencyContactEmailAddresses;
};

Then("there are no emergency contacts", function (this: SpecWorld) {
  assert.deepEqual(emergencyContactsOf(this), []);
});

Then("there is only one emergency contact", function (this: SpecWorld) {
  assert.equal(emergencyContactsOf(this).length, 1);
});

Then(
  "the first emergency contact is {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(emergencyContactsOf(this)[0], address);
  },
);

Then(
  "the second emergency contact is {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(emergencyContactsOf(this)[1], address);
  },
);

Then("they are refused", function (this: SpecWorld) {
  assert.ok(startingOf(this).refusal !== undefined, "The site started.");
});

Then(
  "the refusal names the setting {string}",
  function (this: SpecWorld, setting: string) {
    const { refusal } = startingOf(this);
    assert.ok(refusal instanceof Error, "The site started.");
    assert.ok(refusal.message.includes(setting), refusal.message);
  },
);

Given(
  "the world rankings' lists are at {string} and {string}",
  function (this: SpecWorld, ac: string, gc: string) {
    const { settings } = startingOf(this);
    settings["WORLD_RANKING_AC_ADDRESS"] = ac;
    settings["WORLD_RANKING_GC_ADDRESS"] = gc;
  },
);

Given(
  "only the Association Croquet list is said to be at {string}",
  function (this: SpecWorld, ac: string) {
    startingOf(this).settings["WORLD_RANKING_AC_ADDRESS"] = ac;
  },
);

Given(
  "the world rankings are waited for {string}",
  function (this: SpecWorld, milliseconds: string) {
    startingOf(this).settings["WORLD_RANKING_WAIT_MILLISECONDS"] = milliseconds;
  },
);

Given(
  "the database connections are limited to {string} in the environment",
  function (this: SpecWorld, limit: string) {
    startingOf(this).settings["DATABASE_CONNECTION_LIMIT"] = limit;
  },
);

Given(
  "page requests are allowed {string} a minute in the environment",
  function (this: SpecWorld, allowance: string) {
    startingOf(this).settings["PAGE_REQUESTS_A_MINUTE"] = allowance;
  },
);

Given(
  "the site is told to log at the level {string}",
  function (this: SpecWorld, level: string) {
    startingOf(this).settings["LOG_LEVEL"] = level;
  },
);

const configOf = (world: SpecWorld): Config => {
  const { config, refusal } = startingOf(world);
  assert.ok(
    config !== undefined,
    `The settings were not accepted: ${String(refusal)}`,
  );
  return config;
};

Then(
  "the site logs at the level {string}",
  function (this: SpecWorld, level: string) {
    assert.equal(configOf(this).logLevel, level);
  },
);

Then(
  "the Association Croquet list is read from {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(configOf(this).worldRankingAddresses.ac, address);
  },
);

Then(
  "the Golf Croquet list is read from {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(configOf(this).worldRankingAddresses.gc, address);
  },
);

Then(
  "the world rankings are waited for {int} milliseconds",
  function (this: SpecWorld, milliseconds: number) {
    assert.equal(configOf(this).worldRankingWaitMilliseconds, milliseconds);
  },
);

Then(
  "page requests are allowed {int} a minute",
  function (this: SpecWorld, allowance: number) {
    assert.equal(configOf(this).pageRequestsAMinute, allowance);
  },
);

Then(
  "the database connections are limited to {int}",
  function (this: SpecWorld, limit: number) {
    assert.equal(configOf(this).databaseConnectionLimit, limit);
  },
);

Given(
  "the test control is on for a database the specs made",
  function (this: SpecWorld) {
    const { settings } = startingOf(this);
    settings["TEST_CONTROL_TOKEN"] = "open sesame";
    settings["DATABASE_URL"] =
      "postgres://nobody@localhost:5432/zzz_delete_me_spec_nothing";
  },
);

Given(
  "Google is said to answer at {string}",
  function (this: SpecWorld, address: string) {
    startingOf(this).settings["TEST_GOOGLE_ADDRESS"] = address;
  },
);

Then(
  "Google's keys are read from {string}",
  function (this: SpecWorld, address: string) {
    assert.equal(configOf(this).googleEndpoints.keys, address);
  },
);

Given(
  "the site is said to be at version {string}",
  function (this: SpecWorld, version: string) {
    startingOf(this).settings["TEST_SITE_VERSION"] = version;
  },
);

Then(
  "the site reports version {int}",
  function (this: SpecWorld, version: number) {
    assert.equal(configOf(this).testSiteVersion, version);
  },
);

// Folders ----------------------------------------------------------------------

// The folder a scenario says it made, and where a folder that is not there would
// be, so that a setting can be told one or the other.
const folders = new WeakMap<SpecWorld, { folder: string; missing: string }>();

After(async function (this: SpecWorld) {
  const found = folders.get(this);
  if (found !== undefined) {
    await rm(found.folder, { recursive: true, force: true });
  }
});

Given("a folder the specs made", async function (this: SpecWorld) {
  const folder = await mkdtemp(join(tmpdir(), "croquet-config-"));
  folders.set(this, { folder, missing: join(folder, "not-there") });
});

const folderOf = (world: SpecWorld): { folder: string; missing: string } => {
  const found = folders.get(world);
  assert.ok(found !== undefined, "No folder was made.");
  return found;
};

// A folder that is not there is one inside a folder that is, so that it is none
// whoever runs the scenario.
const nowhere = async (world: SpecWorld): Promise<string> => {
  if (!folders.has(world)) {
    const folder = await mkdtemp(join(tmpdir(), "croquet-config-"));
    folders.set(world, { folder, missing: join(folder, "not-there") });
  }
  return folderOf(world).missing;
};

Given(
  "the help is said to be searched in that folder",
  function (this: SpecWorld) {
    startingOf(this).settings["TEST_HELP_SEARCH_DIRECTORY"] =
      folderOf(this).folder;
  },
);

Given(
  "the help is said to be searched in a folder that is not there",
  async function (this: SpecWorld) {
    startingOf(this).settings["TEST_HELP_SEARCH_DIRECTORY"] =
      await nowhere(this);
  },
);

Then("the help is searched in that folder", function (this: SpecWorld) {
  assert.equal(configOf(this).testHelpSearchDirectory, folderOf(this).folder);
});

Then(
  "the help is searched where the build wrote it",
  function (this: SpecWorld) {
    assert.equal(configOf(this).testHelpSearchDirectory, undefined);
  },
);

Given(
  "the help is said to be read from that folder",
  function (this: SpecWorld) {
    startingOf(this).settings["TEST_HELP_DIRECTORY"] = folderOf(this).folder;
  },
);

Given(
  "the help is said to be read from a folder that is not there",
  async function (this: SpecWorld) {
    startingOf(this).settings["TEST_HELP_DIRECTORY"] = await nowhere(this);
  },
);

Then("the help is read from that folder", function (this: SpecWorld) {
  assert.equal(configOf(this).testHelpDirectory, folderOf(this).folder);
});

Then("the help is read where the build wrote it", function (this: SpecWorld) {
  assert.equal(configOf(this).testHelpDirectory, undefined);
});

Given(
  "emails are said to be written in that folder",
  function (this: SpecWorld) {
    startingOf(this).settings["TEST_EMAIL_FOLDER"] = folderOf(this).folder;
  },
);

Given(
  "emails are said to be written in a folder that is not there",
  async function (this: SpecWorld) {
    startingOf(this).settings["TEST_EMAIL_FOLDER"] = await nowhere(this);
  },
);

// A file where a folder was meant: this very file, which is there and is none.
Given("emails are said to be written in a file", function (this: SpecWorld) {
  startingOf(this).settings["TEST_EMAIL_FOLDER"] = import.meta.filename;
});

Then("emails are written in that folder", function (this: SpecWorld) {
  assert.equal(
    configOf(this).testEmailFolder,
    startingOf(this).settings["TEST_EMAIL_FOLDER"],
  );
});

Then(
  "emails are written where the site writes them",
  function (this: SpecWorld) {
    assert.equal(configOf(this).testEmailFolder, undefined);
  },
);

Given(
  "a caller with no key is said to be allowed {string} requests a day",
  function (this: SpecWorld, written: string) {
    startingOf(this).settings["TEST_API_REQUESTS_A_DAY_WITH_NO_KEY"] = written;
  },
);

Then(
  "a caller with no key is allowed {int} requests a day",
  function (this: SpecWorld, allowed: number) {
    assert.equal(configOf(this).testRequestsADayWithNoKey, allowed);
  },
);

Then(
  "a caller with no key is allowed the usual requests a day",
  function (this: SpecWorld) {
    assert.equal(configOf(this).testRequestsADayWithNoKey, undefined);
  },
);
