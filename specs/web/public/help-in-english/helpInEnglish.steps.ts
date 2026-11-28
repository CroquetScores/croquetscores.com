import { AfterAll, Given, Then } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { lookedAt } from "../../support/looking.js";
import { siteTold } from "../../support/site.js";
import type { WebWorld } from "../../support/world.js";

// The folders made for a site to read its help from, taken away with the run.
const made: string[] = [];

AfterAll(async () => {
  for (const folder of made) await rm(folder, { recursive: true, force: true });
});

// A help that has the page in English and in no other language, which is what a
// language with none of it looks like to the site. Written as the build writes
// a page, and read from there by a site told where it is.
const helpWithOnlyEnglish = async (
  world: WebWorld,
  name: string,
): Promise<void> => {
  const folder = await mkdtemp(join(tmpdir(), "croquet-help-"));
  made.push(folder);
  const file = join(folder, "en", `${name}.json`);
  await mkdir(dirname(file), { recursive: true });
  await writeFile(
    file,
    JSON.stringify({
      title: "In English",
      html: "<h1>In English</h1>\n<p>Only the English page is written.</p>",
      headings: ["In English"],
      text: "Only the English page is written.",
    }),
  );
  world.baseUrl = (await siteTold({ TEST_HELP_DIRECTORY: folder })).baseUrl;
};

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
