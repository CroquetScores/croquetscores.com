import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { loggedSince, markTheLog } from "../../support/site.js";
import type { WebWorld } from "../../support/world.js";

// What the site answered last, and where its log stood before it was asked, so
// that what it logged is what the request made it log.
interface Answered {
  readonly status: number;
  readonly headers: Headers;
  readonly loggedFrom: number;
}

const answers = new WeakMap<WebWorld, Answered>();

const answered = (world: WebWorld): Answered => {
  const found = answers.get(world);
  assert.ok(found !== undefined, "Nothing has been asked for.");
  return found;
};

// Said as from the site's own page, as a program or a browser that was sent
// here would, so that what is asked about is the answer and not the guard
// against other sites.
const asked = async (
  world: WebWorld,
  method: "GET" | "POST",
  path: string,
  body?: string,
): Promise<void> => {
  const loggedFrom = markTheLog();
  const response = await fetch(`${world.baseUrl!}${path}`, {
    method,
    headers: {
      ...world.extraHeaders,
      "x-forwarded-host": "croquetscores.com",
      "sec-fetch-site": "same-origin",
      ...(method === "POST" ? { "content-type": "application/json" } : {}),
    },
    ...(body === undefined ? {} : { body }),
    redirect: "manual",
  });
  await response.arrayBuffer();
  answers.set(world, {
    status: response.status,
    headers: response.headers,
    loggedFrom,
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

Then("the answer is kept for the one reader only", function (this: WebWorld) {
  assert.equal(
    answered(this).headers.get("cache-control"),
    "private, no-cache",
  );
});

Then("the answer is kept by nobody", function (this: WebWorld) {
  assert.equal(answered(this).headers.get("cache-control"), "no-store");
});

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

// 400, which says it could not be understood: not 422, which says it was
// understood and refused.
Then("the route answers that it could not be read", function (this: WebWorld) {
  assert.equal(answered(this).status, 400);
});

// A warning is level 40 and above, as the site's log writes levels.
Then("nothing is logged as a warning", function (this: WebWorld) {
  const warnings = loggedSince(answered(this).loggedFrom).filter((line) => {
    const level = (JSON.parse(line) as { level?: unknown }).level;
    return typeof level === "number" && level >= 40;
  });
  assert.deepEqual(warnings, []);
});
