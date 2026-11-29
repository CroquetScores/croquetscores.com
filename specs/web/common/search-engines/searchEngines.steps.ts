import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { askFor, pageAsked } from "../../support/publicPages.js";
import type { WebWorld } from "../../support/world.js";

// Where nothing says which website, it is the one the setting is about.
const theWebsite = "croquetscores.com";

// A page that needs nothing of its reader: the home page.
const aPage = "/";

When("the robots file is asked for", async function (this: WebWorld) {
  await askFor(this, "/robots.txt", theWebsite);
});

When("a page is asked for", async function (this: WebWorld) {
  await askFor(this, aPage, theWebsite);
});

When(
  "a page of the website at {string} is asked for",
  async function (this: WebWorld, address: string) {
    await askFor(this, aPage, address);
  },
);

// The site is reached at its own address, which is no website's, and the proxy
// in front of it says which website the reader asked for.
When(
  "a page is asked for by way of the proxy for {string}",
  async function (this: WebWorld, forwarded: string) {
    await askFor(this, aPage, forwarded);
  },
);

// Lines rather than a substring, so that "/" is not found inside "/admin".
const disallowed = (world: WebWorld): string[] =>
  pageAsked(world)
    .body.split("\n")
    .filter((line) => line.startsWith("Disallow: "))
    .map((line) => line.slice("Disallow: ".length));

Then("it disallows {string}", function (this: WebWorld, path: string) {
  assert.ok(disallowed(this).includes(path), `${path} is not disallowed.`);
});

Then("it does not disallow {string}", function (this: WebWorld, path: string) {
  assert.ok(!disallowed(this).includes(path), `${path} is disallowed.`);
});

Then("it asks not to be indexed", function (this: WebWorld) {
  assert.match(pageAsked(this).headers.get("x-robots-tag") ?? "", /noindex/);
});

Then("it does not ask not to be indexed", function (this: WebWorld) {
  assert.equal(pageAsked(this).headers.get("x-robots-tag"), null);
});

Then("the answer varies by {string}", function (this: WebWorld, by: string) {
  const varies = (pageAsked(this).headers.get("vary") ?? "")
    .split(",")
    .map((each) => each.trim().toLowerCase());
  assert.ok(varies.includes(by.toLowerCase()), `It does not vary by ${by}.`);
});
