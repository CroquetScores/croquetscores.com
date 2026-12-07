// Searching the help (SearchHelp.feature), through a mediator with the
// handler registered as the site registers it, over a stand-in for the index.
// What was answered, or what asking failed with, is kept as everything a
// mediator answers is.
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { Mediator } from "../../../../../src/application/common/Mediator.js";
import { SearchHelp } from "../../../../../src/application/operations/help/SearchHelp.js";
import { SearchHelpHandler } from "../../../../../src/application/operations/help/SearchHelpHandler.js";
import type {
  HelpSearchIndex,
  HelpSearchResult,
} from "../../../../../src/application/services/HelpSearchIndex.js";
import type { SpecWorld } from "../../../../support/world.js";

interface Searched {
  readonly tag: string;
  readonly rules: string;
  readonly query: string;
}

// Keeps what it was asked, and answers with the pages it was given, in the
// order it was given them, whatever it was asked: which pages match is the
// real index's to say, and saying it again here would be a second index.
class StandInIndex implements HelpSearchIndex {
  readonly searched: Searched[] = [];
  readonly found: HelpSearchResult[] = [];
  failure: Error | undefined;

  fingerprint(): Promise<string | undefined> {
    return Promise.resolve(undefined);
  }

  // Never made here: searching is all these scenarios ask of it.
  replace(): Promise<void> {
    return Promise.resolve();
  }

  search(
    tag: string,
    rules: string,
    query: string,
  ): Promise<readonly HelpSearchResult[]> {
    this.searched.push({ tag, rules, query });
    if (this.failure !== undefined) return Promise.reject(this.failure);
    return Promise.resolve([...this.found]);
  }
}

const indexes = new WeakMap<SpecWorld, StandInIndex>();

const indexOf = (world: SpecWorld): StandInIndex => {
  const index = indexes.get(world);
  assert.ok(index !== undefined, "There is no stand-in for the index.");
  return index;
};

// The page the index was told it finds by `name`, which must be one: a name
// mistyped in a scenario would otherwise change nothing and pass.
const pageFound = (world: SpecWorld, name: string): number => {
  const place = indexOf(world).found.findIndex((page) => page.name === name);
  assert.ok(place !== -1, `The index was not told it finds ${name}.`);
  return place;
};

const changePage = (
  world: SpecWorld,
  name: string,
  change: Partial<HelpSearchResult>,
): void => {
  const { found } = indexOf(world);
  const place = pageFound(world, name);
  found[place] = { ...found[place]!, ...change };
};

// The one search the scenario asked for: a scenario that asks about it means
// the only one, and a second would be something else to look at.
const onlySearch = (world: SpecWorld): Searched => {
  const { searched } = indexOf(world);
  assert.equal(searched.length, 1, "The index was not searched once.");
  return searched[0]!;
};

const pagesAnswered = (world: SpecWorld): readonly HelpSearchResult[] => {
  assert.equal(world.failure, undefined, "Searching the help failed.");
  return world.answer as readonly HelpSearchResult[];
};

const ordinals = ["first", "second", "third"];

const pageAnswered = (world: SpecWorld, ordinal: string): HelpSearchResult => {
  const page = pagesAnswered(world)[ordinals.indexOf(ordinal)];
  assert.ok(page !== undefined, `No ${ordinal} page was answered.`);
  return page;
};

// The failure the stand-in fails with, recognised by being this one and not
// by what it says.
const indexFailure = new Error("The index could not be searched.");

Given("a stand-in for the index of the help", function (this: SpecWorld) {
  indexes.set(this, new StandInIndex());
});

// Found with a title, a score and a snippet of its own, so that a scenario
// that says nothing of them still has a page the reader could be shown.
Given(
  "the index finds the page {string}",
  function (this: SpecWorld, name: string) {
    indexOf(this).found.push({
      name,
      title: `The page ${name}`,
      score: 0.5,
      snippet: `Something of the page ${name}.`,
    });
  },
);

Given(
  "the page {string} is titled {string}",
  function (this: SpecWorld, name: string, title: string) {
    changePage(this, name, { title });
  },
);

Given(
  "the page {string} was found with the score {float}",
  function (this: SpecWorld, name: string, score: number) {
    changePage(this, name, { score });
  },
);

Given(
  "the page {string} was found with the snippet {string}",
  function (this: SpecWorld, name: string, snippet: string) {
    changePage(this, name, { snippet });
  },
);

Given("the index cannot be searched", function (this: SpecWorld) {
  indexOf(this).failure = indexFailure;
});

When(
  "the help is searched in {string} by the rules {string} for {string}",
  async function (this: SpecWorld, tag: string, rules: string, query: string) {
    const mediator = new Mediator();
    mediator.handleQuery(new SearchHelpHandler(indexOf(this)));
    this.answer = undefined;
    this.failure = undefined;
    try {
      this.answer = await mediator.query(new SearchHelp(tag, rules, query));
    } catch (failure) {
      this.failure = failure;
    }
  },
);

Then(
  "the index was searched in {string}",
  function (this: SpecWorld, tag: string) {
    assert.equal(onlySearch(this).tag, tag);
  },
);

Then(
  "the index was searched by the rules {string}",
  function (this: SpecWorld, rules: string) {
    assert.equal(onlySearch(this).rules, rules);
  },
);

Then(
  "the index was searched for {string}",
  function (this: SpecWorld, query: string) {
    assert.equal(onlySearch(this).query, query);
  },
);

Then("the index was searched once", function (this: SpecWorld) {
  assert.equal(indexOf(this).searched.length, 1);
});

Then("no page is answered", function (this: SpecWorld) {
  assert.equal(pagesAnswered(this).length, 0);
});

Then("{int} pages are answered", function (this: SpecWorld, count: number) {
  assert.equal(pagesAnswered(this).length, count);
});

Then(
  /^the (first|second|third) page answered is "([^"]*)"$/,
  function (this: SpecWorld, ordinal: string, name: string) {
    assert.equal(pageAnswered(this, ordinal).name, name);
  },
);

Then(
  "the title of the first page answered is {string}",
  function (this: SpecWorld, title: string) {
    assert.equal(pageAnswered(this, "first").title, title);
  },
);

Then(
  "the score of the first page answered is {float}",
  function (this: SpecWorld, score: number) {
    assert.equal(pageAnswered(this, "first").score, score);
  },
);

Then(
  "the snippet of the first page answered is {string}",
  function (this: SpecWorld, snippet: string) {
    assert.equal(pageAnswered(this, "first").snippet, snippet);
  },
);

Then("searching the help failed as the index did", function (this: SpecWorld) {
  assert.equal(this.failure, indexFailure);
});
