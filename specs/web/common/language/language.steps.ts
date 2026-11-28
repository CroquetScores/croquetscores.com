import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { telling } from "../../support/headers.js";
import { unmarked } from "../../support/languages.js";
import { announcedAs, isMarked, unmarkedWithin } from "../../support/marks.js";
import { wordsFor } from "../../support/words.js";
import type { WebWorld } from "../../support/world.js";

// A browser that says nothing of what its reader reads. The browser's own is
// replaced by an empty one, rather than left to say what the machine does.
Given("a browser that asks for no language", async function (this: WebWorld) {
  await telling(this, "accept-language", "");
});

const list = "form.language select";

// Picked from the list, and made with the button beside it, as a reader does.
When(
  "the language {string} is chosen",
  async function (this: WebWorld, tag: string) {
    const page = this.browserPage;
    await page.selectOption(list, tag);
    await page.click("form.language button[type=submit]");
    await page.waitForLoadState();
  },
);

Then(
  "the language {string} is offered as {string}",
  async function (this: WebWorld, tag: string, name: string) {
    const offered = this.browserPage.locator(
      `${list} option[value=${JSON.stringify(tag)}]`,
    );
    assert.equal(await offered.count(), 1, `${tag} is not offered.`);
    assert.equal((await offered.textContent())?.trim(), name);
    assert.equal(
      await offered.getAttribute("lang"),
      tag,
      `${tag} is not said to be in ${tag}.`,
    );
  },
);

// What the list shows before anyone touches it.
Then(
  "the language {string} is the one in force",
  async function (this: WebWorld, tag: string) {
    assert.equal(await this.browserPage.inputValue(list), tag);
  },
);

// The pages a reader is brought to without having asked for them, by the
// address the site gives them.
When(
  "the page shown after registering is opened",
  async function (this: WebWorld) {
    await this.browserPage.goto(`${this.baseUrl!}/account/welcome`);
  },
);

When(
  "the page asking for scripting is opened",
  async function (this: WebWorld) {
    await this.browserPage.goto(
      `${this.baseUrl!}/account/java-script-required`,
    );
  },
);

When(
  "the page saying registering is suspended is opened",
  async function (this: WebWorld) {
    await this.browserPage.goto(
      `${this.baseUrl!}/account/registrations-suspended`,
    );
  },
);

// Which of the pages the reader is on, by the words it is headed with. Read
// with the test locale's marks taken off, so that the step says the same thing
// whatever language the page is in: what it is here to tell apart is the pages,
// and whether the words came from a catalogue is the step beside it.
Then(
  "the page says the words for {string}",
  async function (this: WebWorld, key: string) {
    const shown = unmarked(await this.browserPage.locator("main").innerText());
    assert.ok(
      shown.includes(wordsFor(key)),
      `The page says ${JSON.stringify(shown)}.`,
    );
  },
);

Then(
  "the way to skip to the content is in the test locale",
  async function (this: WebWorld) {
    const stray = await unmarkedWithin(this, ".skip-link");
    assert.deepEqual(stray, [], "The way to the content came from elsewhere.");
  },
);

Then(
  "the navigation is named in the test locale",
  async function (this: WebWorld) {
    const named = await announcedAs(this, "nav.menu-links");
    assert.ok(named !== null, "The navigation is not named.");
    assert.ok(
      isMarked(named),
      `The navigation is named ${JSON.stringify(named)}.`,
    );
  },
);

// The link most pages carry back to the home page, which names the site as the
// plea does, and takes the name the same way.
Then(
  /^the way back to the home page names the site "([^"]*)"$/,
  async function (this: WebWorld, siteName: string) {
    const back = unmarked(
      await this.browserPage.locator('main a[href="/"]').first().innerText(),
    );
    assert.ok(
      back.includes(siteName),
      `The way back says ${JSON.stringify(back)}.`,
    );
  },
);

// What the page says about the way it is read, which a browser lays the whole
// page out by.
const direction = (world: WebWorld): Promise<string> =>
  world.browserPage.evaluate<string>("document.documentElement.dir");

Then("the page reads from right to left", async function (this: WebWorld) {
  assert.equal(await direction(this), "rtl");
});

Then("the page reads from left to right", async function (this: WebWorld) {
  assert.notEqual(await direction(this), "rtl");
});

// Said on each language in the list, so that its name reads the way its own
// language does whichever way the page around it is read.
const offeredReading = async (
  world: WebWorld,
  tag: string,
): Promise<string | null> => {
  const offered = world.browserPage.locator(
    `form.language select option[value=${JSON.stringify(tag)}]`,
  );
  assert.equal(await offered.count(), 1, `${tag} is not offered.`);
  return offered.getAttribute("dir");
};

Then(
  "the language {string} is offered reading from right to left",
  async function (this: WebWorld, tag: string) {
    assert.equal(await offeredReading(this, tag), "rtl");
  },
);

Then(
  "the language {string} is offered reading from left to right",
  async function (this: WebWorld, tag: string) {
    assert.equal(await offeredReading(this, tag), "ltr");
  },
);
