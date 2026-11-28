import { AfterAll, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { withScripting } from "../../support/browser.js";
import { makeAccount, sessionFor } from "../../support/control.js";
import { evaluateWith } from "../../support/evaluateWith.js";
import { siteTold } from "../../support/site.js";
import type { WebWorld } from "../../support/world.js";

// The languages the help is written in, by the name of the folder it is kept
// in and the tag a reader asks for it by.
const tags: Readonly<Record<string, string>> = {
  english: "en",
  swedish: "sv",
  welsh: "cy",
};

const tagOf = (folder: string): string => {
  const tag = tags[folder];
  assert.ok(tag !== undefined, `The specs do not know ${folder}.`);
  return tag;
};

interface Found {
  readonly title: string;
  readonly url?: string;
}

// What a scenario has said of the help, the reader and the question, and what
// the last asking was answered with.
interface Scene {
  /** Where the pages the scenario wrote are, as the build writes them. */
  readonly folder: string | undefined;
  tag: string | undefined;
  signedIn: boolean;
  question: string | undefined;
  /** The body as sent, where the scenario sends one that is not a question. */
  body: unknown;
  site: string | undefined;
  status: number | undefined;
  error: string | undefined;
  results: readonly Found[] | undefined;
}

const scenes = new WeakMap<WebWorld, Scene>();

const sceneOf = (world: WebWorld): Scene => {
  const scene = scenes.get(world);
  assert.ok(scene !== undefined, "No site with help pages was named.");
  return scene;
};

// The folders made, so that they are taken away when the scenarios are over.
const made: string[] = [];

Given("a site with help pages", async function (this: WebWorld) {
  const folder = await mkdtemp(join(tmpdir(), "croquet-help-"));
  made.push(folder);
  scenes.set(this, {
    folder,
    tag: undefined,
    signedIn: false,
    question: undefined,
    body: undefined,
    site: undefined,
    status: undefined,
    error: undefined,
    results: undefined,
  });
});

// The help as the build wrote it, for a scenario that is about what the help
// says and not about how it is searched. A site is started for it, told no
// folder of pages to search, since the index of what is searched is kept in the
// run's one database, and a scenario that searched pages of its own has left
// them in it. Starting a site makes the index again from the help it reads, so
// the help as written is what is found, whatever was searched before.
Given(
  "a site with the English help as written",
  async function (this: WebWorld) {
    this.baseUrl = (await siteTold({ TEST_HELP_SEARCH_DIRECTORY: "" })).baseUrl;
    scenes.set(this, {
      folder: undefined,
      tag: undefined,
      signedIn: false,
      question: undefined,
      body: undefined,
      site: undefined,
      status: undefined,
      error: undefined,
      results: undefined,
    });
  },
);

// A page as the build writes it: a file of its own beneath its language's
// folder, holding what is searched of it.
Given(
  "the {word} page {string} titled {string} saying {string}",
  async function (
    this: WebWorld,
    folder: string,
    name: string,
    title: string,
    text: string,
  ) {
    const root = sceneOf(this).folder;
    assert.ok(root !== undefined, "This site reads the help as written.");
    const file = join(root, tagOf(folder), `${name}.json`);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, JSON.stringify({ title, headings: [], text }));
  },
);

// Made when the first thing is asked of it, and not before, so that the pages
// the scenario writes are all written before the site reads them.
const siteOf = async (world: WebWorld): Promise<string> => {
  const scene = sceneOf(world);
  if (scene.site !== undefined) return scene.site;
  // Told no folder, the site searches the help the build wrote, as it is run.
  if (scene.folder === undefined) {
    scene.site = world.baseUrl!;
    return scene.site;
  }
  scene.site = (
    await siteTold({ TEST_HELP_SEARCH_DIRECTORY: scene.folder })
  ).baseUrl;
  world.baseUrl = scene.site;
  return scene.site;
};

// The readers ---------------------------------------------------------------------

Given("a(n) {word} reader", function (this: WebWorld, folder: string) {
  sceneOf(this).tag = tagOf(folder);
});

Given(
  "an {word} reader who is not signed in",
  function (this: WebWorld, folder: string) {
    sceneOf(this).tag = tagOf(folder);
  },
);

Given(
  "an {word} reader who is signed in",
  function (this: WebWorld, folder: string) {
    const scene = sceneOf(this);
    scene.tag = tagOf(folder);
    scene.signedIn = true;
  },
);

// The questions -------------------------------------------------------------------

Given(
  "the reader's question {string}",
  function (this: WebWorld, question: string) {
    sceneOf(this).question = question;
  },
);

Given(
  "a question of {int} characters",
  function (this: WebWorld, length: number) {
    sceneOf(this).question = "a".repeat(length);
  },
);

Given("a request that says nothing of a question", function (this: WebWorld) {
  sceneOf(this).body = {};
});

// What a reader's browser sends, which holds the cookie of their session where
// they are signed in, and otherwise only the language it reads.
const headersOf = async (world: WebWorld): Promise<Record<string, string>> => {
  const scene = sceneOf(world);
  const headers: Record<string, string> = {};
  if (scene.tag !== undefined) headers["accept-language"] = scene.tag;
  if (scene.signedIn) {
    await makeAccount({ emailAddress: "reader@example.com" });
    headers["cookie"] = `session=${await sessionFor("reader@example.com")}`;
  }
  return headers;
};

const ask = async (world: WebWorld, body: unknown): Promise<void> => {
  const scene = sceneOf(world);
  const site = await siteOf(world);
  const answer = await fetch(`${site}/api/site/help/search`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
      ...(await headersOf(world)),
    },
    body: JSON.stringify(body),
  });
  scene.status = answer.status;
  const said = (await answer.json().catch(() => ({}))) as {
    results?: Found[];
    error?: string;
  };
  scene.error = said.error;
  if (said.results !== undefined) scene.results = said.results;
};

When("the question is asked", async function (this: WebWorld) {
  const scene = sceneOf(this);
  assert.ok(scene.question !== undefined, "No question was put.");
  await ask(this, { query: scene.question });
});

When("the request is sent", async function (this: WebWorld) {
  await ask(this, sceneOf(this).body);
});

// One more than the site allows, which is the limit it says it has.
When(
  "the question is asked more often than is allowed",
  async function (this: WebWorld) {
    const scene = sceneOf(this);
    assert.ok(scene.question !== undefined, "No question was put.");
    for (let asked = 0; asked < 61; asked++) {
      await ask(this, { query: scene.question });
    }
  },
);

When(
  "the question is asked {int} times",
  async function (this: WebWorld, times: number) {
    const scene = sceneOf(this);
    assert.ok(scene.question !== undefined, "No question was put.");
    for (let asked = 0; asked < times; asked++) {
      await ask(this, { query: scene.question });
    }
  },
);

// What was found -------------------------------------------------------------------

const resultAt = (world: WebWorld, at: number): Found => {
  const result = sceneOf(world).results?.[at];
  assert.ok(result !== undefined, `There is no result number ${at + 1}.`);
  return result;
};

Then("the first result is {string}", function (this: WebWorld, title: string) {
  assert.equal(resultAt(this, 0).title, title);
});

Then(
  "the first result leads to the address {string}",
  function (this: WebWorld, address: string) {
    assert.equal(resultAt(this, 0).url, address);
  },
);

Then(
  "the first result leads to the page {string}",
  function (this: WebWorld, name: string) {
    assert.equal(resultAt(this, 0).url, `/help/${name}`);
  },
);

Then("there are no results", function (this: WebWorld) {
  const { results } = sceneOf(this);
  assert.ok(results !== undefined, "Nothing was searched for.");
  assert.equal(results.length, 0);
});

Then(
  "the question is refused with {string}",
  function (this: WebWorld, code: string) {
    assert.equal(sceneOf(this).status, 400);
    assert.equal(sceneOf(this).error, code);
  },
);

Then("the next question is told to wait", function (this: WebWorld) {
  assert.equal(sceneOf(this).status, 429);
});

// The panel ---------------------------------------------------------------------

const panel = ".help-search";

const openTheHelp = async (world: WebWorld): Promise<void> => {
  const scene = sceneOf(world);
  const site = await siteOf(world);
  if (scene.tag !== undefined) {
    await world.browserContext!.addCookies([
      {
        name: "language",
        value: scene.tag,
        domain: new URL(site).hostname,
        path: "/",
      },
    ]);
  }
  await world.browserPage.goto(`${site}/help`);
};

When("the first page of the help is read", async function (this: WebWorld) {
  await openTheHelp(this);
});

const titleOfThePanel = async (world: WebWorld): Promise<string> =>
  (
    await world.browserPage.locator(`${panel} .help-search-title`).innerText()
  ).trim();

Then(
  "the page has a panel called {string}",
  async function (this: WebWorld, name: string) {
    assert.equal(await this.browserPage.locator(panel).count(), 1);
    assert.equal(await titleOfThePanel(this), name);
  },
);

Then(
  "the panel is called {string}",
  async function (this: WebWorld, name: string) {
    assert.equal(await titleOfThePanel(this), name);
  },
);

Then(
  "the panel comes before the page's first heading",
  async function (this: WebWorld) {
    // Where each is on the page, since the page is laid out top to bottom.
    const panelBox = await this.browserPage.locator(panel).boundingBox();
    const headingBox = await this.browserPage
      .locator("article.help h1, article.help h2")
      .first()
      .boundingBox();
    const before =
      panelBox !== null && headingBox !== null && panelBox.y < headingBox.y;
    assert.ok(before, "The panel is not before the first heading.");
  },
);

// Scripting is a property of a browser made, so the typing makes one that has
// it and opens the help again in it.
When(
  "{string} is typed in the panel",
  async function (this: WebWorld, typed: string) {
    await withScripting(this);
    await openTheHelp(this);
    await this.browserPage.locator("#help-search-field").fill(typed);
  },
);

Then(
  "the panel shows the result {string}",
  async function (this: WebWorld, title: string) {
    const shown = this.browserPage.locator(
      `${panel} .help-search-result-title`,
      { hasText: title },
    );
    await shown.first().waitFor({ timeout: 5000 });
    assert.ok((await shown.count()) >= 1);
  },
);

// Read from the result in the page, by its title, since a string handed to an
// element is not given it.
Then(
  "the words of the result {string} are black",
  async function (this: WebWorld, title: string) {
    await this.browserPage
      .locator(`${panel} .help-search-result-title`, { hasText: title })
      .first()
      .waitFor({ timeout: 5000 });
    // The selector and the title reach the page as data and are never spliced
    // into code.
    const read = await evaluateWith<string | undefined>(
      this.browserPage,
      `({ selector, title }) => { const result = [...document.querySelectorAll(selector)].find((each) => each.querySelector(".help-search-result-title")?.textContent === title); return result === undefined ? undefined : getComputedStyle(result.querySelector(".help-search-snippet")).color; }`,
      { selector: `${panel} .help-search-results li`, title },
    );
    assert.equal(typeof read, "string", `There is no result called ${title}.`);
    assert.equal(read, "rgb(0, 0, 0)");
  },
);

// Without scripting ---------------------------------------------------------------

const formAnswer = new WeakMap<WebWorld, string>();

When(
  "{string} is asked of the help as a form",
  async function (this: WebWorld, typed: string) {
    const site = await siteOf(this);
    const answer = await fetch(
      `${site}/help?question=${encodeURIComponent(typed)}`,
      { headers: await headersOf(this) },
    );
    formAnswer.set(this, await answer.text());
  },
);

// Asked the way a page without scripting asks.
const askAsAForm = async (
  world: WebWorld,
  address: string,
  times: number,
): Promise<void> => {
  const scene = sceneOf(world);
  const site = await siteOf(world);
  for (let asked = 0; asked < times; asked++) {
    const answer = await fetch(`${site}${address}`, {
      headers: await headersOf(world),
    });
    await answer.text();
    scene.status = answer.status;
  }
};

When(
  "the question is asked by the form more often than is allowed",
  async function (this: WebWorld) {
    const scene = sceneOf(this);
    assert.ok(scene.question !== undefined, "No question was put.");
    await askAsAForm(
      this,
      `/help?question=${encodeURIComponent(scene.question)}`,
      61,
    );
  },
);

When(
  "the question is asked by the form {int} times",
  async function (this: WebWorld, times: number) {
    const scene = sceneOf(this);
    assert.ok(scene.question !== undefined, "No question was put.");
    await askAsAForm(
      this,
      `/help?question=${encodeURIComponent(scene.question)}`,
      times,
    );
  },
);

When(
  "the help is opened more often than the questions are allowed",
  async function (this: WebWorld) {
    await askAsAForm(this, "/help", 61);
  },
);

Then("the next opening is not told to wait", function (this: WebWorld) {
  assert.equal(sceneOf(this).status, 200);
});

Then(
  "the page shows the result {string}",
  function (this: WebWorld, title: string) {
    const page = formAnswer.get(this);
    assert.ok(page !== undefined, "The help was not asked.");
    assert.ok(
      page.includes(`<span class="help-search-result-title">${title}</span>`),
      "The page does not show the result.",
    );
  },
);

// The folders the scenarios made are taken away with the run.
AfterAll(async () => {
  for (const folder of made) await rm(folder, { recursive: true, force: true });
});
