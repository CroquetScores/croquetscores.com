import { Given, Then } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { aHelpHolding } from "../../support/helpFolders.js";
import { lookedAt } from "../../support/looking.js";
import { siteTold } from "../../support/site.js";
import type { WebWorld } from "../../support/world.js";

// A help that has the page in English and in no other language, which is what a
// language with none of it looks like to the site.
const helpWithOnlyEnglish = (world: WebWorld, name: string): Promise<void> =>
  aHelpHolding(world, [
    {
      tag: "en",
      name,
      title: "In English",
      html: "<h1>In English</h1><p>Only the English page is written.</p>",
    },
  ]);

Given(
  "the help has no Welsh privacy statement",
  async function (this: WebWorld) {
    await helpWithOnlyEnglish(this, "privacy");
  },
);

Given("the help has no Welsh terms of use", async function (this: WebWorld) {
  await helpWithOnlyEnglish(this, "terms-of-use");
});

Given(
  "the help has no Welsh terms of use for those who write",
  async function (this: WebWorld) {
    await helpWithOnlyEnglish(this, "admin/terms-of-use");
  },
);

Given(
  "the help has no Welsh data deletion policy",
  async function (this: WebWorld) {
    await helpWithOnlyEnglish(this, "data-deletion-policy");
  },
);

// Told as a deployment is told it, by the settings the site is started with.
Given(
  "the site is told its administrator is {string}",
  async function (this: WebWorld, emailAddress: string) {
    this.baseUrl = (
      await siteTold({ ADMINISTRATOR_EMAIL_ADDRESS: emailAddress })
    ).baseUrl;
  },
);

const inEnglish = (world: WebWorld): void => {
  assert.match(lookedAt(world), /<article class="help" lang="en"/);
};

Then("the statement is in English", function (this: WebWorld) {
  inEnglish(this);
});

Then("the terms are in English", function (this: WebWorld) {
  inEnglish(this);
});

Then("the policy is in English", function (this: WebWorld) {
  inEnglish(this);
});
