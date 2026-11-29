import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../support/world.js";

// What the running site answered last. Asked with a plain request, since what
// is read is the headers the site sends and not what a browser makes of them.
const answers = new WeakMap<WebWorld, Headers>();

const asked = async (world: WebWorld, url: string): Promise<void> => {
  const response = await fetch(`${world.baseUrl!}${url}`, {
    headers: { "x-forwarded-host": "croquetscores.com" },
    redirect: "manual",
  });
  await response.arrayBuffer();
  answers.set(world, response.headers);
};

const header = (world: WebWorld, name: string): string => {
  const headers = answers.get(world);
  assert.ok(headers !== undefined, "Nothing has been asked for.");
  const value = headers.get(name);
  assert.ok(value !== null, `The answer has no ${name} header.`);
  return value;
};

// What the policy says about one kind of thing, as the places it names.
const policyFor = (world: WebWorld, directive: string): string[] => {
  const found = header(world, "content-security-policy")
    .split(";")
    .map((part) => part.trim().split(/\s+/))
    .find(([name]) => name === directive);
  assert.ok(found !== undefined, `The policy says nothing of ${directive}.`);
  return found.slice(1);
};

When("a reader asks for a page", async function (this: WebWorld) {
  await asked(this, "/");
});

When(
  "a reader asks for a page that is not there",
  async function (this: WebWorld) {
    await asked(this, "/nothing-here");
  },
);

When(
  "a reader asks for a file that is not a page",
  async function (this: WebWorld) {
    // Found as a reader's browser would find it: in the page's own markup.
    const page = await fetch(`${this.baseUrl!}/`, {
      headers: { "x-forwarded-host": "croquetscores.com" },
    });
    const href = /href="(\/assets\/[^"]+\.css)"/.exec(await page.text())?.[1];
    assert.ok(href !== undefined, "The page names no stylesheet.");
    await asked(this, href);
  },
);

Then(
  "it asks to be reached only over a secure connection",
  function (this: WebWorld) {
    assert.match(header(this, "strict-transport-security"), /max-age=\d+/);
  },
);

Then("it asks for that for a year", function (this: WebWorld) {
  assert.match(header(this, "strict-transport-security"), /max-age=31536000/);
});

Then(
  "it does not ask for that of the sites beneath this one",
  function (this: WebWorld) {
    assert.doesNotMatch(
      header(this, "strict-transport-security"),
      /includeSubDomains/i,
    );
  },
);

Then("it asks that its kind is not guessed", function (this: WebWorld) {
  assert.equal(header(this, "x-content-type-options"), "nosniff");
});

Then("it asks not to be framed", function (this: WebWorld) {
  assert.equal(header(this, "x-frame-options"), "DENY");
});

Then("it has a policy", function (this: WebWorld) {
  assert.notEqual(header(this, "content-security-policy"), "");
});

Then("its policy allows no site to frame it", function (this: WebWorld) {
  assert.deepEqual(policyFor(this, "frame-ancestors"), ["'none'"]);
});

Then("its policy allows loading from the site", function (this: WebWorld) {
  assert.ok(policyFor(this, "default-src").includes("'self'"));
});

Then("its policy allows nothing else by default", function (this: WebWorld) {
  assert.deepEqual(policyFor(this, "default-src"), ["'self'"]);
});

Then("its policy allows no plug-ins", function (this: WebWorld) {
  assert.deepEqual(policyFor(this, "object-src"), ["'none'"]);
});

Then("its policy allows no other base address", function (this: WebWorld) {
  assert.deepEqual(policyFor(this, "base-uri"), ["'self'"]);
});

Then(
  "its policy allows scripts from {string}",
  function (this: WebWorld, place: string) {
    assert.ok(policyFor(this, "script-src").includes(place));
  },
);

Then(
  "its policy allows forms to be sent to {string}",
  function (this: WebWorld, place: string) {
    assert.ok(policyFor(this, "form-action").includes(place));
  },
);

Then(
  "its policy allows forms to be sent to nowhere else",
  function (this: WebWorld) {
    const named = new Set([
      "'self'",
      "https://www.paypal.com",
      "https://accounts.google.com",
    ]);
    for (const place of policyFor(this, "form-action")) {
      assert.ok(named.has(place), `Forms may be sent to ${place}.`);
    }
  },
);

Then(
  "its policy allows frames from {string}",
  function (this: WebWorld, place: string) {
    assert.ok(policyFor(this, "frame-src").includes(place));
  },
);

Then(
  "its policy allows requests to {string}",
  function (this: WebWorld, place: string) {
    assert.ok(policyFor(this, "connect-src").includes(place));
  },
);

Then("its policy allows frames from the site", function (this: WebWorld) {
  assert.ok(policyFor(this, "frame-src").includes("'self'"));
});

// A directive is held to the places named for it, so that a place added to one
// by mistake is noticed, and not only the places the scenarios above ask for.
const onlyThese = (world: WebWorld, directive: string, named: string[]) => {
  assert.deepEqual([...policyFor(world, directive)].sort(), [...named].sort());
};

Then("its policy allows scripts from nowhere else", function (this: WebWorld) {
  onlyThese(this, "script-src", [
    "'self'",
    "'unsafe-inline'",
    "https://www.google.com",
    "https://www.gstatic.com",
    "https://static.cloudflareinsights.com",
  ]);
});

Then("its policy allows requests to nowhere else", function (this: WebWorld) {
  onlyThese(this, "connect-src", [
    "'self'",
    "https://www.google.com",
    "https://cloudflareinsights.com",
  ]);
});

Then("its policy allows images from nowhere else", function (this: WebWorld) {
  onlyThese(this, "img-src", ["'self'", "data:"]);
});

Then("its policy allows styles from nowhere else", function (this: WebWorld) {
  onlyThese(this, "style-src", ["'self'", "'unsafe-inline'"]);
});

Then("its policy allows frames from nowhere else", function (this: WebWorld) {
  onlyThese(this, "frame-src", ["'self'", "https://www.google.com"]);
});
