// The files a page is made of (staticFiles.feature), asked for as a browser asks
// for them: by the names the page gives them.
import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { answeredOf, askPlainly } from "../../support/plainRequests.js";
import type { WebWorld } from "../../support/world.js";

// What the home page, or the admin's, names a file by, found as a browser finds
// it, in the markup.
const nameIn = async (
  world: WebWorld,
  page: string,
  pattern: RegExp,
): Promise<string> => {
  await askPlainly(world, page);
  const found = pattern.exec(answeredOf(world).body)?.[1];
  assert.ok(
    found !== undefined,
    `${page} names no such file: ${String(answeredOf(world).status)} ${answeredOf(world).body.slice(0, 300)} ${String(answeredOf(world).headers.get("location"))}`,
  );
  return found;
};

const stylesheetOfTheSite = (world: WebWorld): Promise<string> =>
  nameIn(world, "/", /href="(\/assets\/[^"]+\.css)"/);

When("the admin's script is asked for", async function (this: WebWorld) {
  await askPlainly(
    this,
    await nameIn(this, "/admin/", /src="(\/admin\/assets\/[^"]+\.js)"/),
  );
});

When("the admin's stylesheet is asked for", async function (this: WebWorld) {
  await askPlainly(
    this,
    await nameIn(this, "/admin/", /href="(\/admin\/assets\/[^"]+\.css)"/),
  );
});

When(
  "the site's stylesheet is asked for by a name with another hash",
  async function (this: WebWorld) {
    const name = await stylesheetOfTheSite(this);
    await askPlainly(
      this,
      name.replace(/\.[0-9a-f]{8}\.css$/, ".00000000.css"),
    );
  },
);

When(
  "the site's stylesheet is asked for by a name with no hash",
  async function (this: WebWorld) {
    const name = await stylesheetOfTheSite(this);
    await askPlainly(this, name.replace(/\.[0-9a-f]{8}\.css$/, ".css"));
  },
);

When("{string} is asked for", async function (this: WebWorld, path: string) {
  await askPlainly(this, path);
});

Then("the file is served as a stylesheet", function (this: WebWorld) {
  assert.equal(answeredOf(this).status, 200);
  assert.match(
    answeredOf(this).headers.get("content-type") ?? "",
    /^text\/css/,
  );
});

Then("the file is served as a script", function (this: WebWorld) {
  assert.equal(answeredOf(this).status, 200);
  assert.match(
    answeredOf(this).headers.get("content-type") ?? "",
    /javascript/,
  );
});

Then("the file is not empty", function (this: WebWorld) {
  assert.ok(answeredOf(this).body.length > 0);
});

Then(
  "the file is kept for a year and never changes",
  function (this: WebWorld) {
    assert.equal(
      answeredOf(this).headers.get("cache-control"),
      "public, max-age=31536000, immutable",
    );
  },
);

Then("the file is kept for a minute", function (this: WebWorld) {
  assert.equal(
    answeredOf(this).headers.get("cache-control"),
    "public, max-age=60",
  );
});

Then("the answer is that there is nothing there", function (this: WebWorld) {
  assert.equal(answeredOf(this).status, 404);
});

Then(
  "the file is checked again each time it is used",
  function (this: WebWorld) {
    assert.equal(
      answeredOf(this).headers.get("cache-control"),
      "public, max-age=0",
    );
  },
);

Then("the answer is the admin's page", function (this: WebWorld) {
  assert.equal(answeredOf(this).status, 200);
  assert.match(answeredOf(this).body, /<div id="root">/);
});

Then("the reader is sent to sign in", function (this: WebWorld) {
  assert.ok(answeredOf(this).status >= 300 && answeredOf(this).status < 400);
  assert.match(
    answeredOf(this).headers.get("location") ?? "",
    /^\/account\/sign-in/,
  );
});
