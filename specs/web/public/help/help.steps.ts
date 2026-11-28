import { defineParameterType, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { aHelpHolding } from "../../support/helpFolders.js";
import { telling } from "../../support/headers.js";
import type { WebWorld } from "../../support/world.js";

// The languages a scenario names, in the words a reader would use, and the tag
// the site knows each by.
const languages: Readonly<Record<string, string>> = {
  English: "en",
  Welsh: "cy",
  Swedish: "sv",
  German: "de",
  "Egyptian Arabic": "ar-EG",
};

// Unquoted, so that a step saying "the page is in Welsh" is not mistaken for
// one saying "the page is in "cy"".
defineParameterType({
  name: "helpLanguage",
  regexp: /English|Welsh|Swedish|German|Egyptian Arabic/,
  transformer: (name: string) => languages[name]!,
});

// What the site last answered, as the reader's browser sent for it.
const answers = new WeakMap<WebWorld, { body: string; headers: Headers }>();

// What the reader's browser sends, which is a cookie where the reader has chosen
// a language and the languages it asks for where it says so.
const sent = (world: WebWorld): Record<string, string> => ({
  ...world.extraHeaders,
  "x-forwarded-host": "croquetscores.com",
});

const open = async (world: WebWorld, address: string): Promise<Response> => {
  const response = await fetch(`${world.baseUrl!}${address}`, {
    headers: sent(world),
    redirect: "manual",
  });
  return response;
};

const read = async (world: WebWorld, address: string): Promise<void> => {
  const response = await open(world, address);
  const body = await response.text();
  answers.set(world, { body, headers: response.headers });
  // Kept where the steps that ask of a page's status look.
  world.looked = { body, status: response.status };
};

Given(
  "the reader has chosen {helpLanguage}",
  async function (this: WebWorld, tag: string) {
    await telling(this, "cookie", `language=${tag}`);
  },
);

// The browser's own request header, and so what the site goes by where the
// reader has chosen nothing.
Given(
  "a browser that asks for {helpLanguage}",
  async function (this: WebWorld, tag: string) {
    await telling(this, "accept-language", tag);
  },
);

// A help that has the page in English and in no other language, with a picture
// of its own, which is what a language with none of it looks like to the site.
const picture = (language: string): Buffer =>
  Buffer.from(`${language} picture`);

const pageWithAPicture = (tag: string, name: string) => ({
  tag,
  name,
  title: "Players",
  html: `<h1>Players</h1>\n<p><img src="/help/images/${name}.png" alt="Players"></p>`,
});

Given(
  "the help has the page {string} only in English",
  async function (this: WebWorld, name: string) {
    await aHelpHolding(
      this,
      [pageWithAPicture("en", name)],
      [{ tag: "en", name: `${name}.png`, bytes: picture("English") }],
    );
  },
);

Given(
  "the help has the page {string} in English and in Welsh, each with a picture of its own",
  async function (this: WebWorld, name: string) {
    await aHelpHolding(
      this,
      [pageWithAPicture("en", name), pageWithAPicture("cy", name)],
      [
        { tag: "en", name: `${name}.png`, bytes: picture("English") },
        { tag: "cy", name: `${name}.png`, bytes: picture("Welsh") },
      ],
    );
  },
);

Given(
  "the help has the page {string} in English and in Welsh, with a picture made only in English",
  async function (this: WebWorld, name: string) {
    await aHelpHolding(
      this,
      [pageWithAPicture("en", name), pageWithAPicture("cy", name)],
      [{ tag: "en", name: `${name}.png`, bytes: picture("English") }],
    );
  },
);

When("the help is opened", async function (this: WebWorld) {
  await read(this, "/help");
});

When(
  "the help page {string} is opened",
  async function (this: WebWorld, name: string) {
    await read(this, `/help/${name}`);
  },
);

const answer = (world: WebWorld): { body: string; headers: Headers } => {
  const found = answers.get(world);
  assert.ok(found !== undefined, "No page was opened.");
  return found;
};

const article = (world: WebWorld): string => {
  const found = /<article class="help"[^>]*>/.exec(answer(world).body);
  assert.ok(found !== null, "The page is not a page of the help.");
  return found[0];
};

Then("the page is in {helpLanguage}", function (this: WebWorld, tag: string) {
  assert.match(article(this), new RegExp(`lang="${tag}"`));
});

Then("the page is shown from right to left", function (this: WebWorld) {
  assert.match(answer(this).body, /<html[^>]* dir="rtl"/);
});

Then(
  "the page varies by the language the reader has chosen",
  function (this: WebWorld) {
    const vary = answer(this).headers.get("vary") ?? "";
    assert.ok(vary.includes("Cookie"), "The page does not vary by cookie.");
    assert.ok(
      vary.includes("Accept-Language"),
      "The page does not vary by what the browser asks for.",
    );
  },
);

Then(
  "the page is the one about players in a standard tournament",
  function (this: WebWorld) {
    assert.match(
      article(this),
      /data-page="tournament-managers\/standard-tournament\/players"/,
    );
  },
);

Then("the page is the one about the home screen", function (this: WebWorld) {
  assert.match(article(this), /data-page="readers\/home-screen"/);
});

Then(
  "the page is the one for world ranking officers",
  function (this: WebWorld) {
    assert.match(article(this), /data-page="world-ranking-officers"/);
  },
);

const everyThatLeadsSomewhere = async (
  world: WebWorld,
  attribute: "href" | "src",
  prefix: string,
): Promise<void> => {
  const found = [
    ...answer(world).body.matchAll(new RegExp(`${attribute}="([^"]+)"`, "g")),
  ]
    .map((match) => match[1]!.replace(/&amp;/g, "&"))
    .filter((address) => address.startsWith(prefix));
  assert.ok(found.length > 0, `The page has no ${attribute} to ${prefix}.`);
  for (const address of found) {
    const response = await open(world, address.split("#")[0]!);
    await response.arrayBuffer();
    assert.equal(response.status, 200, `${address} is not there.`);
  }
};

Then(
  "every link into the help leads to a page",
  async function (this: WebWorld) {
    await everyThatLeadsSomewhere(this, "href", "/help/");
  },
);

Then("every picture is found", async function (this: WebWorld) {
  await everyThatLeadsSomewhere(this, "src", "/help/images/");
});

// The picture a page shows first, asked for as the page names it.
const firstPicture = async (world: WebWorld): Promise<Response> => {
  const found = /<img [^>]*src="([^"]+)"/.exec(answer(world).body);
  assert.ok(found !== null, "The page shows no picture.");
  return open(world, found[1]!.replace(/&amp;/g, "&"));
};

// Told apart by what is in it, which the scenario wrote for each language.
Then(
  "the first picture on the page is the {helpLanguage} one",
  async function (this: WebWorld, tag: string) {
    const shown = Buffer.from(await (await firstPicture(this)).arrayBuffer());
    const wanted = picture(
      Object.keys(languages).find((name) => languages[name] === tag)!,
    );
    assert.ok(shown.equals(wanted), "The picture is not that language's.");
  },
);

Then(
  "the first picture on the page asks to be checked again",
  async function (this: WebWorld) {
    const response = await firstPicture(this);
    await response.arrayBuffer();
    assert.ok(
      (response.headers.get("cache-control") ?? "").includes("no-cache"),
    );
    assert.ok(response.headers.get("etag") !== null);
  },
);
