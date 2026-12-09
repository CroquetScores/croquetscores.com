import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { speakingIn } from "../../../../src/web/common/language.js";
import { siteFooter } from "../../../../src/web/common/layout.js";
import { english } from "../../../../src/web/languages/english.js";
import type { SpecWorld } from "../../../support/world.js";

// Kept beside the world rather than on it, since nothing else reads them and
// the world is loaded by every spec in the repository.
const versions = new WeakMap<SpecWorld, number>();
const drawn = new WeakMap<SpecWorld, string>();

Given(
  "a site running version {int}",
  function (this: SpecWorld, version: number) {
    versions.set(this, version);
  },
);

When("the footer is drawn", function (this: SpecWorld) {
  drawn.set(
    this,
    siteFooter({
      speaking: speakingIn(english, [english]),
      siteName: "Croquet Scores",
      theme: "system",
      path: "/",
      tryWebsite: false,
      administratorEmailAddress: "admin@example.com",
      version: versions.get(this),
    }),
  );
});

Then(
  "the footer carries the version {string}",
  function (this: SpecWorld, version: string) {
    const carried = /<p class="site-version">([^<]*)<\/p>/.exec(
      drawn.get(this) ?? "",
    )?.[1];
    assert.equal(carried?.trim(), version);
  },
);
