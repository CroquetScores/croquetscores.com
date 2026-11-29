import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { ask } from "../../support/helpOfEveryLanguage.js";
import type { WebWorld } from "../../support/world.js";

// The English page, read as the section of it a reader looks at is found: by the
// bookmark its heading carries.
const english = new WeakMap<WebWorld, string>();

When(
  "the English page {string} is read",
  async function (this: WebWorld, name: string) {
    english.set(this, await ask(this, `/help/${name}`, "en"));
  },
);

const html = (world: WebWorld): string => {
  const found = english.get(world);
  assert.ok(found !== undefined, "No page was read.");
  return found;
};

// The words of some markup, as a reader reads them.
const wordsIn = (markup: string): string =>
  markup
    .replace(/<[^>]*>/g, " ")
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&amp;/g, "&")
    .replace(/\s+/g, " ");

// What lies under the heading with the bookmark `bookmark`, up to the next
// heading of its level.
const sectionOf = (world: WebWorld, bookmark: string): string => {
  const page = html(world);
  const opening = new RegExp(`<h2 id="${bookmark}">`).exec(page);
  assert.ok(opening !== null, `The page has no section ${bookmark}.`);
  const from = opening.index + opening[0].length;
  const next = page.indexOf("<h2", from);
  return wordsIn(page.slice(from, next === -1 ? undefined : next));
};

Then(
  "the section {string} says {string}",
  function (this: WebWorld, bookmark: string, words: string) {
    assert.ok(
      sectionOf(this, bookmark).includes(words),
      `${bookmark} does not say ${words}.`,
    );
  },
);

Then(
  "the section {string} says {string} before {string}",
  function (this: WebWorld, bookmark: string, first: string, second: string) {
    const section = sectionOf(this, bookmark);
    const at = section.indexOf(first);
    assert.ok(at !== -1, `${bookmark} does not say ${first}.`);
    assert.ok(
      section.indexOf(second, at + first.length) !== -1,
      `${bookmark} does not say ${second} after ${first}.`,
    );
  },
);

Then(
  "the section {string} does not say {string}",
  function (this: WebWorld, bookmark: string, words: string) {
    assert.ok(
      !sectionOf(this, bookmark).includes(words),
      `${bookmark} says ${words}.`,
    );
  },
);

Then("the help page says {string}", function (this: WebWorld, words: string) {
  assert.ok(wordsIn(html(this)).includes(words), `It does not say ${words}.`);
});
