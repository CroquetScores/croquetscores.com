import { Given, Then } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../support/world.js";

// What a scenario says about the request it sends, until it is judged: which
// website it is for, and what a browser would say of where it came from.
interface Described {
  method: string;
  host: string;
  secFetchSite: string | undefined;
  origin: string | undefined;
}

const described = new WeakMap<WebWorld, Described>();

const describedOf = (world: WebWorld): Described => {
  const found = described.get(world);
  assert.ok(found !== undefined, "No request has been described.");
  return found;
};

Given(
  "a {word} request addressed to {string}",
  function (this: WebWorld, method: string, host: string) {
    described.set(this, {
      method,
      host,
      secFetchSite: undefined,
      origin: undefined,
    });
  },
);

Given(
  "the browser says it came from {string}",
  function (this: WebWorld, from: string) {
    describedOf(this).secFetchSite = from;
  },
);

Given("the browser does not say where it came from", function (this: WebWorld) {
  describedOf(this).secFetchSite = undefined;
});

Given("its origin is {string}", function (this: WebWorld, origin: string) {
  describedOf(this).origin = origin;
});

Given("it has no origin", function (this: WebWorld) {
  describedOf(this).origin = undefined;
});

// Sent to an address of the API that is not there, since what is judged is
// where the request came from, before any route is looked for, and the answer
// is JSON that names the refusal by its code.
const refusedByTheSite = async (world: WebWorld): Promise<boolean> => {
  const request = describedOf(world);
  const response = await fetch(`${world.baseUrl!}/api/nothing-is-here`, {
    method: request.method,
    headers: {
      "x-forwarded-host": request.host,
      ...(request.secFetchSite === undefined
        ? {}
        : { "sec-fetch-site": request.secFetchSite }),
      ...(request.origin === undefined ? {} : { origin: request.origin }),
    },
    redirect: "manual",
  });
  const body = await response.text();
  return body.includes("Request.CrossSite");
};

Then("it is let through", async function (this: WebWorld) {
  assert.equal(await refusedByTheSite(this), false);
});

Then("it is refused", async function (this: WebWorld) {
  assert.equal(await refusedByTheSite(this), true);
});
