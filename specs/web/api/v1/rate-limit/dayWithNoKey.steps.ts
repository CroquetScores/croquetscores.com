import { Given, When } from "@cucumber/cucumber";

import { siteTold } from "../../../support/site.js";
import type { WebWorld } from "../../../support/world.js";
import { asked } from "../apiOfApps.js";

// The site is told a smaller day's allowance for a caller with no key, as a site
// that has the test control may be. Nothing sends a key, so every caller is
// counted by its address, which the machine the scenario runs on is trusted to
// say, as the site behind its proxy says it.
Given(
  "the API allows a caller with no key {int} requests a day",
  async function (this: WebWorld, allowed: number) {
    this.baseUrl = (
      await siteTold({ TEST_API_REQUESTS_A_DAY_WITH_NO_KEY: String(allowed) })
    ).baseUrl;
  },
);

// The list of tournaments, which asks nothing of the caller but an address.
const ask = async (world: WebWorld): Promise<void> => {
  await asked(world, "/api/v1/tournaments?year=2026", {});
};

Given(
  "the caller has asked {int} times",
  async function (this: WebWorld, times: number) {
    for (let each = 0; each < times; each++) await ask(this);
  },
);

When("the caller asks", async function (this: WebWorld) {
  await ask(this);
});
