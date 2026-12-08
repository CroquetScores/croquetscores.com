import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import {
  answeredOf as answered,
  askPlainly,
} from "../../support/plainRequests.js";
import { loggedSince, markTheLog } from "../../support/site.js";
import type { WebWorld } from "../../support/world.js";

// Where the site's log stood before it was asked, so that what it logged is what
// the request made it log.
const loggedFrom = new WeakMap<WebWorld, number>();

const asked = async (
  world: WebWorld,
  method: "GET" | "POST",
  path: string,
  body?: string,
): Promise<void> => {
  loggedFrom.set(world, markTheLog());
  await askPlainly(world, path, {
    method,
    ...(body === undefined ? {} : { body }),
  });
};

// An address of the API that takes a body, which is all these need of it: the
// body is refused before the route is reached.
const apiRoute = "/api/site/api-keys/limits";

When("a page that is not there is asked for", async function (this: WebWorld) {
  await asked(this, "GET", "/nothing-is-here");
});

When(
  "an API address that is not there is asked for",
  async function (this: WebWorld) {
    await asked(this, "GET", "/api/nothing-is-here");
  },
);

// A null character in the slug, as "%00", where a scanner puts one. No tournament
// need be there: the address used to fail when it was looked up, before
// anything was found at it.
When(
  "a tournament's address holding a null character is asked for",
  async function (this: WebWorld) {
    await asked(this, "GET", "/2026/ac/spring%00");
  },
);

// Matched by no route, so that it is the not-found handler that is asked
// whether the address is there, and not a route's.
When(
  "an address of no page holding a null character is asked for",
  async function (this: WebWorld) {
    await asked(this, "GET", "/nothing-is-here%00");
  },
);

When(
  "an API address holding a null character is asked for",
  async function (this: WebWorld) {
    await asked(this, "GET", "/api/nothing-is-here%00");
  },
);

// Said as the address carries it, escaped, since that is what is sent.
When(
  "the home page is asked for with {string} in its query",
  async function (this: WebWorld, escaped: string) {
    await asked(this, "GET", `/?q=${escaped}`);
  },
);

// A body that says it is JSON and is not. The server refuses it itself, before
// any route runs.
When(
  "something that cannot be read is sent to an API route",
  async function (this: WebWorld) {
    await asked(this, "POST", apiRoute, "{");
  },
);

// What a program that scans the site sends: it says the body is JSON and then
// sends nothing.
When(
  "an empty body that says it is JSON is sent to an API route",
  async function (this: WebWorld) {
    await asked(this, "POST", apiRoute);
  },
);

// Named among what it varies by, rather than the whole header, so that adding
// something else to vary by does not fail a scenario about cookies.
const variesBy = (world: WebWorld, what: string): void => {
  const vary = answered(world).headers.get("vary") ?? "";
  assert.ok(
    vary
      .split(",")
      .map((each) => each.trim().toLowerCase())
      .includes(what.toLowerCase()),
    `The answer varies by ${vary}.`,
  );
};

Then(
  "the answer says it varies by the reader's cookies",
  function (this: WebWorld) {
    variesBy(this, "Cookie");
  },
);

Then(
  "the answer says it varies by the languages the browser asks for",
  function (this: WebWorld) {
    variesBy(this, "Accept-Language");
  },
);

Then("the answer is that nothing is there", function (this: WebWorld) {
  assert.equal(answered(this).status, 404, answered(this).body);
});

// 400, which says it could not be understood: not 422, which says it was
// understood and refused.
Then("the route answers that it could not be read", function (this: WebWorld) {
  assert.equal(answered(this).status, 400);
});

// A warning is level 40 and above, as the site's log writes levels.
Then("nothing is logged as a warning", function (this: WebWorld) {
  const warnings = loggedSince(loggedFrom.get(this) ?? 0).filter((line) => {
    const level = (JSON.parse(line) as { level?: unknown }).level;
    return typeof level === "number" && level >= 40;
  });
  assert.deepEqual(warnings, []);
});
