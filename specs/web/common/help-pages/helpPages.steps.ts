import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { eachRead, readEach } from "../../support/helpOfEveryLanguage.js";
import type { WebWorld } from "../../support/world.js";

// The help of every language, as the running site sends it (the steps that read
// it are in `specs/web/support/helpOfEveryLanguage.ts`, since the page about the
// home screen is held to the same thing).

When(
  "the {string} tournament's {string} page of each is read",
  async function (this: WebWorld, kind: string, page: string) {
    await readEach(this, `tournament-managers/${kind}-tournament/${page}`);
  },
);

When("the first page of each is read", async function (this: WebWorld) {
  await readEach(this, "");
});

// The article of a page, which is what the page's own words make: the panel to
// ask a question in, and the shell around it, are the site's and not the help's.
const articleOf = (page: string): string =>
  /<article class="help"[^>]*>([\s\S]*?)<\/article>/.exec(page)?.[1] ?? "";

// The list that follows the heading with the bookmark `id`, as the stylesheet
// finds it, as the HTML between that list's tags.
const listAfter = (html: string, id: string): string => {
  const found = new RegExp(
    `<h2 id="${id}">[\\s\\S]*?</h2>\\s*<ul>([\\s\\S]*?)</ul>`,
  ).exec(html);
  assert.ok(found !== null, `There is no list after the bookmark ${id}.`);
  return found[1] ?? "";
};

const hrefsIn = (html: string): string[] =>
  [...html.matchAll(/<a href="([^"]*)"/g)].map((each) => each[1] ?? "");

Then(
  "each has {int} popular questions",
  function (this: WebWorld, count: number) {
    for (const { tag, page } of eachRead(this)) {
      assert.equal(
        hrefsIn(listAfter(articleOf(page), "popular-questions")).length,
        count,
        tag,
      );
    }
  },
);

const places = [
  "first",
  "second",
  "third",
  "fourth",
  "fifth",
  "sixth",
  "seventh",
];

Then(
  "the {word} popular question of each leads to {string}",
  function (this: WebWorld, number: string, address: string) {
    const at = places.indexOf(number);
    assert.ok(at !== -1, `There is no ${number} question.`);
    for (const { tag, page } of eachRead(this)) {
      assert.equal(
        hrefsIn(listAfter(articleOf(page), "popular-questions"))[at],
        address,
        tag,
      );
    }
  },
);

Then("each has {int} subjects", function (this: WebWorld, count: number) {
  for (const { tag, page } of eachRead(this)) {
    assert.equal(
      hrefsIn(listAfter(articleOf(page), "subjects")).length,
      count,
      tag,
    );
  }
});

Then(
  "each has a subject leading to {string}",
  function (this: WebWorld, address: string) {
    for (const { tag, page } of eachRead(this)) {
      assert.ok(
        hrefsIn(listAfter(articleOf(page), "subjects")).includes(address),
        `${tag} has no subject leading to ${address}.`,
      );
    }
  },
);

// A card is a title and, in a paragraph of its own beneath, its words: a list
// item of two paragraphs.
Then(
  "each subject of each has words under its title",
  function (this: WebWorld) {
    for (const { tag, page } of eachRead(this)) {
      const items = [
        ...listAfter(articleOf(page), "subjects").matchAll(
          /<li>([\s\S]*?)<\/li>/g,
        ),
      ];
      assert.equal(items.length, 5, tag);
      for (const item of items) {
        const paragraphs = [...(item[1] ?? "").matchAll(/<p>([\s\S]*?)<\/p>/g)];
        assert.equal(paragraphs.length, 2, `${tag}: ${item[1]}`);
        assert.ok((paragraphs[1]?.[1] ?? "").trim().length > 0, tag);
      }
    }
  },
);

// Nothing before the first section: the sentence that said what the help was for
// is not on the page. The page's title is the site's to place, above the panel
// and not in the article, so the article begins with the popular questions.
Then(
  "each has the popular questions straight after its title",
  function (this: WebWorld) {
    for (const { tag, page } of eachRead(this)) {
      assert.match(
        articleOf(page).trim(),
        /^(?:<h1>[^<]*<\/h1>\s*)?<h2 id="popular-questions">/,
        tag,
      );
    }
  },
);
