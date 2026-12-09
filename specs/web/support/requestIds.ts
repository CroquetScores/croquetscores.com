// A form's request id written over before it is sent, as anybody can write
// over anything in the address a form is sent to. Here rather than beside one
// feature, because every page that makes an id is held to what it does with
// one it did not make.
import { Given } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { randomBytes } from "node:crypto";

import { evaluateWith } from "./evaluateWith.js";
import type { WebWorld } from "./world.js";

// Random rather than one letter over and over, because Postgres compresses
// what it keeps, and a run of one letter would fit where an id of the same
// length that could not be compressed would not.
const madeUp = (length: number): string =>
  randomBytes(length).toString("base64url").slice(0, length);

Given(
  "the form's request id is written over with one {int} characters long",
  async function (this: WebWorld, length: number) {
    const form = this.browserPage.locator('main form[action*="request="]');
    assert.equal(
      await form.count(),
      1,
      "The page has no form, or more than one, that carries a request id.",
    );
    // Written over in place, so that whatever else the address carries, a
    // reader's link among it, goes as it was drawn.
    const action = (await form.getAttribute("action")) ?? "";
    await evaluateWith(
      this.browserPage,
      `(action) => {
        document
          .querySelector('main form[action*="request="]')
          .setAttribute("action", action);
      }`,
      action.replace(/([?&]request=)[^&]*/, `$1${madeUp(length)}`),
    );
  },
);
