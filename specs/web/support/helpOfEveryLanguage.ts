import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "./world.js";

// The help of every language the site is written in, as the running site sends
// it, a page at a time, in the language a reader asks for it in. Plain requests,
// since what is read is the markup of the page and a browser would draw it. Here
// because the page about the home screen and the first page of the help are both
// held to being written in every language, in the same words.

export const ask = async (
  world: WebWorld,
  address: string,
  language: string,
): Promise<string> => {
  const response = await fetch(`${world.baseUrl!}${address}`, {
    headers: {
      "x-forwarded-host": "croquetscores.com",
      cookie: `language=${language}`,
    },
  });
  assert.equal(response.status, 200, `${address} in ${language} is not there.`);
  return response.text();
};

// What the page says it is written in, which is not the language asked for where
// the language has not written it and the English page is shown instead.
const writtenIn = (page: string): string | undefined =>
  /<article class="help" lang="([^"]+)"/.exec(page)?.[1];

// The languages the site offers, as the list in its footer names them, less the
// test locale, which is not a language anybody writes the help in.
const languagesOf = async (world: WebWorld): Promise<string[]> => {
  const page = await ask(world, "/help", "en");
  const list = /<select[^>]*>([\s\S]*?)<\/select>/.exec(
    /<form class="language"[\s\S]*?<\/form>/.exec(page)?.[0] ?? "",
  )?.[1];
  assert.ok(list !== undefined, "The page offers no languages.");
  return [...list.matchAll(/<option[^>]*value="([^"]+)"/g)]
    .map((found) => found[1]!)
    .filter((tag) => tag !== "en-XA");
};

const everyLanguage = new WeakMap<WebWorld, readonly string[]>();
const everyRead = new WeakMap<
  WebWorld,
  readonly { readonly tag: string; readonly page: string }[]
>();

Given("the help of every language", async function (this: WebWorld) {
  const tags = await languagesOf(this);
  assert.ok(tags.length > 1, "The site offers only one language.");
  everyLanguage.set(this, tags);
});

/** Reads the page called `name` in every language, each as written in its own. */
export const readEach = async (
  world: WebWorld,
  name: string,
): Promise<void> => {
  const read = [];
  for (const tag of everyLanguage.get(world) ?? []) {
    const page = await ask(world, name === "" ? "/help" : `/help/${name}`, tag);
    // Held to being the page in its own language, not the English one shown for
    // want of it, which would pass every scenario about it.
    assert.equal(writtenIn(page), tag, `${tag} has no page ${name}.`);
    read.push({ tag, page });
  }
  assert.ok(read.length > 0, "No language was read.");
  everyRead.set(world, read);
};

When(
  "the page {string} of each is read",
  async function (this: WebWorld, name: string) {
    await readEach(this, name);
  },
);

Then("each has a title", function (this: WebWorld) {
  for (const { tag, page } of everyRead.get(this) ?? []) {
    assert.match(
      page,
      /<article class="help"[\s\S]*?<h1[^>]*>[^<]+<\/h1>/,
      tag,
    );
  }
});

Then(
  "each has the bookmark {string}",
  function (this: WebWorld, bookmark: string) {
    for (const { tag, page } of everyRead.get(this) ?? []) {
      assert.ok(
        page.includes(`id="${bookmark}"`),
        `${tag} has no ${bookmark}.`,
      );
    }
  },
);

Then("each links to {string}", function (this: WebWorld, address: string) {
  for (const { tag, page } of everyRead.get(this) ?? []) {
    assert.ok(
      page.includes(`href="${address}"`),
      `${tag} does not link to it.`,
    );
  }
});

/** What was read of each language's page, as the article the site sends. */
export const eachRead = (
  world: WebWorld,
): readonly { readonly tag: string; readonly page: string }[] => {
  const read = everyRead.get(world) ?? [];
  assert.ok(read.length > 0, "No page was read.");
  return read;
};
