import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { loadConfig } from "../../../../src/infrastructure/config/Config.js";
import type { SpecWorld } from "../../../support/world.js";

// The setting a scenario is about, among everything the config loader insists
// on before it will answer at all. None of the rest is reached.
const settingsWith = (searchEngines: string): NodeJS.ProcessEnv => ({
  DATABASE_URL: "postgres://nobody@localhost:5432/nothing",
  SESSION_COOKIE_SECRET: "not a secret",
  TOKEN_SIGNING_KEY: "not a key",
  ACCOUNT_ENCRYPTION_KEY: "not a key",
  ACCOUNT_EMAIL_ADDRESS_HASH_KEY: "not a key",
  ADMINISTRATOR_EMAIL_ADDRESS: "nobody@example.com",
  ADMINISTRATOR_EMAIL_FROM_NAME: "Nobody",
  SEARCH_ENGINES_WELCOME: searchEngines,
});

Given(
  "the site is told nothing about search engines",
  function (this: SpecWorld) {
    this.searchEnginesSetting = "";
  },
);

Given(
  "the site is told search engines are welcome",
  function (this: SpecWorld) {
    this.searchEnginesSetting = "true";
  },
);

Given(
  "the site is told search engines are not welcome",
  function (this: SpecWorld) {
    this.searchEnginesSetting = "false";
  },
);

Given(
  "the site is told search engines are {string}",
  function (this: SpecWorld, setting: string) {
    this.searchEnginesSetting = setting;
  },
);

When("the site is started", function (this: SpecWorld) {
  try {
    loadConfig(settingsWith(this.searchEnginesSetting ?? ""));
    this.startingFailed = undefined;
  } catch (refusal) {
    this.startingFailed = refusal;
  }
});

Then("it is up", function (this: SpecWorld) {
  assert.equal(this.startingFailed, undefined);
});

Then("the setting is refused", function (this: SpecWorld) {
  assert.ok(this.startingFailed !== undefined, "The site started.");
});

Then("the refusal names the setting", function (this: SpecWorld) {
  assert.ok(this.startingFailed instanceof Error, "The site started.");
  assert.match(this.startingFailed.message, /SEARCH_ENGINES_WELCOME/);
});
