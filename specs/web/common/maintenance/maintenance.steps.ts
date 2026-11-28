import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { makeAccount, sessionFor } from "../../support/control.js";
import type { WebWorld } from "../../support/world.js";

// The site while its database access is turned off for maintenance
// (`maintenance.feature`). Asked with a plain request, since what is read is
// what the site sends and not how a browser draws it; the switch itself is
// turned by the steps of `specs/web/support/databaseAccess.ts`.

// Said literally, so that a changed wording fails the scenarios that say it.
const down = "The site is down for maintenance.";
const unavailable = "The site is unavailable";
const longer = "It is taking longer than expected and will be back soon.";

interface Answered {
  readonly status: number;
  readonly headers: Headers;
  readonly body: string;
}

const answers = new WeakMap<WebWorld, Answered>();

const answered = (world: WebWorld): Answered => {
  const found = answers.get(world);
  assert.ok(found !== undefined, "Nothing has been asked for.");
  return found;
};

const json = (world: WebWorld): Record<string, unknown> =>
  JSON.parse(answered(world).body) as Record<string, unknown>;

const asked = async (world: WebWorld, path: string): Promise<void> => {
  const response = await fetch(`${world.baseUrl!}${path}`, {
    headers: {
      ...world.extraHeaders,
      "x-forwarded-host": "croquetscores.com",
      ...(world.apiSession === undefined
        ? {}
        : { cookie: `session=${world.apiSession}` }),
    },
    redirect: "manual",
  });
  answers.set(world, {
    status: response.status,
    headers: response.headers,
    body: await response.text(),
  });
};

Given(
  "the reader holds a session as {string}",
  async function (this: WebWorld, address: string) {
    if (!this.accountNames.has(address)) {
      await makeAccount({ emailAddress: address });
      this.accountNames.set(address, "Sam Someone");
    }
    this.apiSession = await sessionFor(address);
  },
);

When("the home page is requested", async function (this: WebWorld) {
  await asked(this, "/");
});

When("the sign in page is requested", async function (this: WebWorld) {
  await asked(this, "/account/sign-in");
});

When(
  "the tournaments are requested through the API",
  async function (this: WebWorld) {
    await asked(this, "/api/site/tournaments");
  },
);

When(
  "the status of database access is requested",
  async function (this: WebWorld) {
    await asked(this, "/api/site/database-access");
  },
);

When("the site's stylesheet is asked for", async function (this: WebWorld) {
  // Found as a reader's browser would find it: in the page's own markup.
  await asked(this, "/");
  const href = /href="(\/assets\/[^"]+\.css)"/.exec(answered(this).body)?.[1];
  assert.ok(href !== undefined, "The page names no stylesheet.");
  await asked(this, href);
});

When("the site's health check is asked for", async function (this: WebWorld) {
  await asked(this, "/api/site/health");
});

// What the page says -------------------------------------------------------

Then("the reader is told the site is unavailable", function (this: WebWorld) {
  const { status, body } = answered(this);
  assert.equal(status, 503, body);
  assert.ok(body.includes(unavailable), "The page does not say so.");
});

Then(
  "the page says the site is down for maintenance",
  function (this: WebWorld) {
    assert.ok(answered(this).body.includes(down));
  },
);

Then(
  "the page does not say the site is down for maintenance",
  function (this: WebWorld) {
    assert.ok(!answered(this).body.includes(down));
  },
);

Then("the page does not say the server failed", function (this: WebWorld) {
  const { headers, body } = answered(this);
  assert.match(headers.get("content-type") ?? "", /^text\/html/);
  assert.doesNotMatch(body, /Something went wrong/);
});

Then(
  "the page tells the reader {string}",
  function (this: WebWorld, said: string) {
    assert.ok(answered(this).body.includes(said));
  },
);

Then(
  "the page does not hold the markup {string}",
  function (this: WebWorld, markup: string) {
    assert.ok(!answered(this).body.includes(markup));
  },
);

Then(
  "the page says the site is expected back in {int} minutes",
  function (this: WebWorld, minutes: number) {
    const said = /It is expected back in[^<]*|It is taking longer[^<]*/.exec(
      answered(this).body,
    );
    assert.equal(
      said?.[0],
      `It is expected back in ${String(minutes)} minutes.`,
    );
  },
);

Then(
  "the page says the site is expected back in {int} minute",
  function (this: WebWorld, minutes: number) {
    assert.equal(minutes, 1);
    assert.ok(answered(this).body.includes("It is expected back in 1 minute."));
  },
);

Then(
  "the page says it is taking longer than expected",
  function (this: WebWorld) {
    assert.ok(answered(this).body.includes(longer));
  },
);

Then(
  "the page does not say how many minutes are expected",
  function (this: WebWorld) {
    const body = answered(this).body;
    assert.ok(
      !body.includes("It is expected back in 1 minute.") &&
        !/expected back in \d+ minutes/.test(body),
    );
  },
);

Then("the page has the site's header and footer", function (this: WebWorld) {
  const body = answered(this).body;
  assert.match(body, /class="site-bar"/);
  assert.match(body, /class="site-footer"/);
});

Then("the home page is answered", function (this: WebWorld) {
  assert.equal(answered(this).status, 200, answered(this).body);
});

// What a program is told -----------------------------------------------------

Then(
  "the route answers that the site is unavailable",
  function (this: WebWorld) {
    assert.equal(answered(this).status, 503, answered(this).body);
  },
);

Then("the answer says {string}", function (this: WebWorld, code: string) {
  assert.equal(json(this).error, code);
});

Then(
  "the answer says to wait {int} seconds before asking again",
  function (this: WebWorld, seconds: number) {
    assert.equal(answered(this).headers.get("retry-after"), String(seconds));
  },
);

Then(
  "the answer says {int} minutes are expected",
  function (this: WebWorld, minutes: number) {
    assert.equal(json(this).minutes, minutes);
  },
);

Then(
  "the answer says the words are {string}",
  function (this: WebWorld, said: string) {
    assert.equal(json(this).words, said);
  },
);

Then(
  "the answer does not take the session cookie away",
  function (this: WebWorld) {
    const cookies = answered(this).headers.getSetCookie();
    assert.deepEqual(
      cookies.filter((cookie) => cookie.startsWith("session=")),
      [],
    );
  },
);

Then(
  "the account menu does not offer the account's own pages",
  function (this: WebWorld) {
    const body = answered(this).body;
    assert.doesNotMatch(body, /href="\/account\/profile"/);
    assert.doesNotMatch(body, /action="\/account\/sign-out"/);
  },
);

Then(
  "the route answers with the status of database access",
  function (this: WebWorld) {
    assert.equal(answered(this).status, 200, answered(this).body);
    assert.equal(json(this).off, true);
  },
);

Then("the stylesheet is served", function (this: WebWorld) {
  assert.equal(answered(this).status, 200);
  assert.match(answered(this).headers.get("content-type") ?? "", /text\/css/);
});

Then("the health check says the site is well", function (this: WebWorld) {
  assert.equal(answered(this).status, 200, answered(this).body);
  assert.equal(json(this).status, "ok");
});
