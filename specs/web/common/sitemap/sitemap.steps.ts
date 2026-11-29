import { Then } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { pageAsked } from "../../support/publicPages.js";
import type { WebWorld } from "../../support/world.js";

// The addresses a sitemap names, as a search engine reads them.
const located = (world: WebWorld): string[] =>
  [...pageAsked(world).body.matchAll(/<loc>([^<]*)<\/loc>/g)].map((found) =>
    found[1]!.replace(/&amp;/g, "&"),
  );

Then("it is an XML sitemap", function (this: WebWorld) {
  const asked = pageAsked(this);
  assert.match(asked.headers.get("content-type") ?? "", /xml/);
  assert.ok(asked.body.includes("<urlset"));
});

Then("it lists {string}", function (this: WebWorld, address: string) {
  assert.ok(located(this).includes(address), `${address} is not listed.`);
});

Then("it does not list {string}", function (this: WebWorld, address: string) {
  assert.ok(!located(this).includes(address), `${address} is listed.`);
});

Then("it lists {string} once", function (this: WebWorld, address: string) {
  assert.equal(located(this).filter((each) => each === address).length, 1);
});

Then(
  "it names the sitemap {string}",
  function (this: WebWorld, address: string) {
    const body = pageAsked(this).body;
    assert.ok(
      located(this).includes(address) || body.includes(`Sitemap: ${address}`),
      `${address} is not named.`,
    );
  },
);

Then("it names no sitemap", function (this: WebWorld) {
  assert.ok(!pageAsked(this).body.includes("Sitemap:"));
});

Then("it is checked again before it is used", function (this: WebWorld) {
  assert.match(pageAsked(this).headers.get("cache-control") ?? "", /no-cache/);
});
