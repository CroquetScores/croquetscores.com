import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { judge, type Ignored } from "../../../scripts/npm-audit.mjs";
import type { SpecWorld } from "../../support/world.js";

// What npm audit --json would have said, built up by the steps in its own
// shape, and the entries of the ignore list. Kept here and not in the shared
// world, since no other feature has a use for them.
interface Audit {
  vulnerabilities: Record<string, { via: object[] }>;
  error?: { summary: string };
  ignored: Ignored[];
  judged?: { passes: boolean; said: string[] };
}

const audits = new WeakMap<SpecWorld, Audit>();

const audit = (world: SpecWorld): Audit => {
  let found = audits.get(world);
  if (found === undefined) {
    found = { vulnerabilities: {}, ignored: [] };
    audits.set(world, found);
  }
  return found;
};

Given("nothing is ignored", function (this: SpecWorld) {
  audit(this).ignored = [];
});

Given("npm audit reports no advisories", function (this: SpecWorld) {
  audit(this).vulnerabilities = {};
});

Given(
  "npm audit reports the advisory {string} of {word} severity in {string}",
  function (this: SpecWorld, id: string, severity: string, name: string) {
    const vulnerabilities = audit(this).vulnerabilities;
    vulnerabilities[name] ??= { via: [] };
    vulnerabilities[name].via.push({
      source: 1,
      name,
      dependency: name,
      title: `A problem in ${name}`,
      url: `https://github.com/advisories/${id}`,
      severity,
      range: "*",
    });
  },
);

Given(
  "npm audit failed, saying {string}",
  function (this: SpecWorld, summary: string) {
    audit(this).error = { summary };
  },
);

Given(
  "{string} is ignored because {string}",
  function (this: SpecWorld, advisory: string, reason: string) {
    audit(this).ignored.push({ advisory, reason });
  },
);

When("the audit is judged", function (this: SpecWorld) {
  const given = audit(this);
  const report = given.error
    ? { error: given.error }
    : { vulnerabilities: given.vulnerabilities };
  given.judged = judge(report, given.ignored);
});

const judged = (world: SpecWorld): { passes: boolean; said: string } => {
  const given = audit(world).judged;
  assert.ok(given !== undefined, "The audit was not judged.");
  return { passes: given.passes, said: given.said.join("\n") };
};

Then("the audit fails", function (this: SpecWorld) {
  assert.equal(judged(this).passes, false, judged(this).said);
});

Then("the audit passes", function (this: SpecWorld) {
  assert.equal(judged(this).passes, true, judged(this).said);
});

Then("the audit says {string}", function (this: SpecWorld, text: string) {
  assert.ok(judged(this).said.includes(text), judged(this).said);
});
