import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import type { LightMyRequestResponse } from "fastify";

import { EmailAddress } from "../../../../src/domain/aggregates/accounts/value-objects/EmailAddress.js";
import { ReadOnlyDate } from "../../../../src/domain/common/ReadOnlyDate.js";
import type { SpecWorld } from "../../../support/world.js";
import {
  builtFor,
  mount,
  restart,
  settingOf,
} from "../../support/application.js";
import { accountsThrough } from "../../support/accounts.js";
import { clockFor } from "../../support/clock.js";

const pagePath = "/example-page";
const aStyleSheet = "/assets/example.css";

// Where each scenario's asker is said to be. Two addresses are enough: one
// that asks too often, and another that has not.
const oneAddress = "10.0.0.1";
const anotherAddress = "10.0.0.2";

// What the scenario has asked for and been told, and how often the example page
// was drawn, which is what a request that reached the database would have
// done.
interface Asking {
  answers: LightMyRequestResponse[];
  pageDrawn: number;
  cookie: string | undefined;
}

const askings = new WeakMap<SpecWorld, Asking>();

const askingOf = (world: SpecWorld): Asking => {
  let found = askings.get(world);
  if (found === undefined) {
    found = { answers: [], pageDrawn: 0, cookie: undefined };
    askings.set(world, found);
  }
  return found;
};

const askFor = async (
  world: SpecWorld,
  url: string,
  times: number,
  address: string,
): Promise<void> => {
  const asking = askingOf(world);
  for (let each = 0; each < times; each += 1) {
    asking.answers.push(
      await builtFor(world).application.server.inject({
        method: "GET",
        url,
        remoteAddress: address,
        ...(asking.cookie === undefined
          ? {}
          : { headers: { cookie: asking.cookie } }),
      }),
    );
  }
};

const lastAnswer = (world: SpecWorld): LightMyRequestResponse => {
  const found = askingOf(world).answers.at(-1);
  assert.ok(found !== undefined, "Nothing has been asked for.");
  return found;
};

Given(
  "the site allows {int} page requests a minute",
  async function (this: SpecWorld, allowance: number) {
    settingOf(this)["PAGE_REQUESTS_A_MINUTE"] = String(allowance);
    await restart(this);
    const asking = askingOf(this);
    mount(this, (application) => {
      application.server.get(pagePath, (_request, reply) => {
        asking.pageDrawn += 1;
        return reply
          .type("text/html; charset=utf-8")
          .send("<p>The example page.</p>");
      });
    });
  },
);

Given("the reader is signed in", async function (this: SpecWorld) {
  const { application } = builtFor(this);
  const now = (): ReadOnlyDate =>
    ReadOnlyDate.from(new Date(clockFor(this).now.getTime()));
  const address = "reader@example.com";
  await accountsThrough(application, now).give(address, {
    confirmed: true,
    noPassword: true,
  });
  const id = await application.unitOfWork.inTransaction(async () => {
    const account = await application.accountsByEmailAddress.find(
      EmailAddress.from(address),
    );
    assert.ok(account !== undefined, `No account for ${address}.`);
    return application.sessions.start(account, now());
  });
  askingOf(this).cookie = `session=${id}`;
});

When(
  "a page is asked for {int} times from one address",
  async function (this: SpecWorld, times: number) {
    await askFor(this, pagePath, times, oneAddress);
  },
);

Given(
  "a page was asked for {int} times from one address",
  async function (this: SpecWorld, times: number) {
    await askFor(this, pagePath, times, oneAddress);
  },
);

When(
  "a page is asked for from another address",
  async function (this: SpecWorld) {
    await askFor(this, pagePath, 1, anotherAddress);
  },
);

When(
  "a page is asked for from the same address",
  async function (this: SpecWorld) {
    await askFor(this, pagePath, 1, oneAddress);
  },
);

When(
  "a style sheet is asked for {int} times from one address",
  async function (this: SpecWorld, times: number) {
    await askFor(this, aStyleSheet, times, oneAddress);
  },
);

Then("every one is answered", function (this: SpecWorld) {
  const { answers } = askingOf(this);
  assert.ok(answers.length > 0, "Nothing has been asked for.");
  for (const [index, answer] of answers.entries()) {
    assert.notEqual(
      answer.statusCode,
      429,
      `Request ${index + 1} was refused for asking too often.`,
    );
  }
});

Then("it is answered", function (this: SpecWorld) {
  assert.equal(lastAnswer(this).statusCode, 200, lastAnswer(this).body);
});

Then("the fourth is refused as asking too often", function (this: SpecWorld) {
  const fourth = askingOf(this).answers[3];
  assert.ok(fourth !== undefined, "Only three were asked for.");
  assert.equal(fourth.statusCode, 429, fourth.body);
});

Then(
  "the refusal says how long to wait before asking again",
  function (this: SpecWorld) {
    const refused = askingOf(this).answers.find(
      (answer) => answer.statusCode === 429,
    );
    assert.ok(refused !== undefined, "Nothing was refused.");
    assert.match(String(refused.headers["retry-after"]), /^\d+$/);
  },
);

Then("no connection is taken for it", function (this: SpecWorld) {
  const asking = askingOf(this);
  assert.equal(lastAnswer(this).statusCode, 429);
  // Drawn for the three that were let through and not for the one that was not.
  assert.equal(asking.pageDrawn, 3);
});
