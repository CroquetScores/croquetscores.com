// What the features that ask the site with plain requests share: the answer last
// given, how the site is asked, and what is said of an answer in the same words
// by more than one of them. Plain requests, since what is read is what the site
// sends and not how a browser draws it. Here rather than beside one feature,
// because two definitions of the same words leave Cucumber unable to choose.
import { Given, Then } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "./world.js";

export interface Answered {
  readonly status: number;
  readonly headers: Headers;
  readonly body: string;
}

const answers = new WeakMap<WebWorld, Answered>();

/** Keeps what the site answered, as the answer the scenario's steps read. */
export const keepAnswer = (world: WebWorld, answer: Answered): void => {
  answers.set(world, answer);
};

/** What the site last answered the scenario. */
export const answeredOf = (world: WebWorld): Answered => {
  const found = answers.get(world);
  assert.ok(found !== undefined, "Nothing has been asked for.");
  return found;
};

/** What the site last answered, read as the JSON it is. */
export const jsonOf = (world: WebWorld): Record<string, unknown> =>
  JSON.parse(answeredOf(world).body) as Record<string, unknown>;

/**
 * Asks the site for `path` as the scenario's reader would: with the session they
 * hold as the cookie, the languages their browser asks for, and the website a
 * proxy says was asked for. A change is said to come from the site's own page,
 * as a form posted from it does, so that what is asked about is the answer and
 * not the guard against other sites.
 */
export const askPlainly = async (
  world: WebWorld,
  path: string,
  options: { method?: "GET" | "POST"; body?: string; form?: boolean } = {},
): Promise<void> => {
  const method = options.method ?? "GET";
  const response = await fetch(`${world.baseUrl!}${path}`, {
    method,
    headers: {
      ...world.extraHeaders,
      "x-forwarded-host": "croquetscores.com",
      ...(world.apiSession === undefined
        ? {}
        : { cookie: `session=${world.apiSession}` }),
      ...(method === "POST"
        ? {
            "sec-fetch-site": "same-origin",
            "content-type":
              options.form === true
                ? "application/x-www-form-urlencoded"
                : "application/json",
          }
        : {}),
    },
    ...(options.body === undefined ? {} : { body: options.body }),
    redirect: "manual",
  });
  keepAnswer(world, {
    status: response.status,
    headers: response.headers,
    body: await response.text(),
  });
};

// Said literally, so that a changed wording fails the scenarios that say it.
const unavailable = "The site is unavailable";
const failed = "Something went wrong";

// Asking -----------------------------------------------------------------------

// Said as a Given as well as a When by being defined once, which Cucumber lets
// either keyword use.
Given("the home page is asked for", async function (this: WebWorld) {
  await askPlainly(this, "/");
});

Given(
  "the tournaments are asked for through the API",
  async function (this: WebWorld) {
    await askPlainly(this, "/api/v1/tournaments?year=2026");
  },
);

// What an answer says ------------------------------------------------------------

Then("the reader is told the site is unavailable", function (this: WebWorld) {
  const { status, body } = answeredOf(this);
  assert.equal(status, 503, body);
  assert.ok(body.includes(unavailable), "The page does not say so.");
});

Then(
  "the route answers that the site is unavailable",
  function (this: WebWorld) {
    assert.equal(answeredOf(this).status, 503, answeredOf(this).body);
  },
);

// The website's own API names a refusal as its error and the apps' as its code.
Then("the answer says {string}", function (this: WebWorld, code: string) {
  const said = jsonOf(this);
  assert.equal(said.error ?? said.code, code);
});

Then("the home page is answered", function (this: WebWorld) {
  const { status, headers, body } = answeredOf(this);
  assert.equal(status, 200, body);
  assert.match(headers.get("content-type") ?? "", /^text\/html/);
});

Then("the page does not say the server failed", function (this: WebWorld) {
  const { headers, body } = answeredOf(this);
  assert.match(headers.get("content-type") ?? "", /^text\/html/);
  assert.doesNotMatch(body, new RegExp(failed));
});

Then(
  "the answer does not take the session cookie away",
  function (this: WebWorld) {
    const touched = answeredOf(this)
      .headers.getSetCookie()
      .filter((cookie) => cookie.startsWith("session="));
    assert.deepEqual(touched, []);
  },
);

Then(
  "the account menu does not offer the account's own pages",
  function (this: WebWorld) {
    const body = answeredOf(this).body;
    assert.doesNotMatch(body, /href="\/account\/profile"/);
    assert.doesNotMatch(body, /action="\/account\/sign-out"/);
  },
);

Then("the answer is kept for the one reader only", function (this: WebWorld) {
  assert.equal(
    answeredOf(this).headers.get("cache-control"),
    "private, no-cache",
  );
});

Then("the answer is kept by nobody", function (this: WebWorld) {
  assert.equal(answeredOf(this).headers.get("cache-control"), "no-store");
});
