import { Given, Then } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { sayWaysBackWereAsked } from "../../support/control.js";
import { telling } from "../../support/headers.js";
import { unmarked } from "../../support/languages.js";
import { siteTold } from "../../support/site.js";
import { wordsFor } from "../../support/words.js";
import type { WebWorld } from "../../support/world.js";

// The addresses a scenario says its request was forwarded through, the
// reader's first, as each proxy in turn appends the address it was reached from.
const chains = new WeakMap<WebWorld, string[]>();

const chainOf = (world: WebWorld): string[] => {
  let found = chains.get(world);
  if (found === undefined) {
    found = [];
    chains.set(world, found);
  }
  return found;
};

Given(
  "the site is told nothing forwards requests to it",
  async function (this: WebWorld) {
    this.baseUrl = (await siteTold({ TRUSTED_PROXY: "" })).baseUrl;
  },
);

Given(
  "the site is told requests are forwarded by {string}",
  async function (this: WebWorld, proxies: string) {
    this.baseUrl = (await siteTold({ TRUSTED_PROXY: proxies })).baseUrl;
  },
);

Given(
  "it says it was forwarded from {string}",
  function (this: WebWorld, ipAddress: string) {
    chainOf(this).push(ipAddress);
  },
);

// Each hop after the reader's own address, in the order the proxies that wrote
// them come: the one nearest this site is written last.
Given(
  "it says that was forwarded on by {string}",
  function (this: WebWorld, ipAddress: string) {
    chainOf(this).push(ipAddress);
  },
);

// The address is counted when the limit spent from it is the one the site holds
// the request to: ten askings for a way back in were made from that address
// and from none other, so the page says to try again later only if the request
// was counted as coming from it.
Then(
  "it is counted as coming from {string}",
  async function (this: WebWorld, ipAddress: string) {
    await sayWaysBackWereAsked(ipAddress, 10, 5);
    const chain = chainOf(this);
    if (chain.length > 0) {
      await telling(this, "x-forwarded-for", chain.join(", "));
    }
    const page = this.browserPage;
    await page.goto(`${this.baseUrl!}/account/forgot-password`);
    await page.fill(
      'section.dialog input[name="emailAddress"]',
      "nobody@example.com",
    );
    await page.click('section.dialog button[type="submit"]');
    await page.waitForLoadState();
    const content = unmarked((await page.locator("main").textContent()) ?? "");
    assert.ok(
      content.includes(wordsFor("forgotPassword.tryAgainLater")),
      `The request was not counted as coming from ${ipAddress}.`,
    );
  },
);
