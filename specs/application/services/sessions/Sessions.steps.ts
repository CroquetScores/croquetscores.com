import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { Sessions } from "../../../../src/application/services/Sessions.js";
import { AccountId } from "../../../../src/domain/aggregates/accounts/AccountId.js";
import { ReadOnlyDate } from "../../../../src/domain/common/ReadOnlyDate.js";
import type { SpecWorld } from "../../../support/world.js";

// What stands behind "a store of sessions" is decided by the steps of whatever
// implements it (specs/infrastructure/), since this feature is written for any
// store and these steps may name none.
const storeOf = (world: SpecWorld): Sessions => {
  assert.ok(world.sessionsKept !== undefined, "There is no store of sessions.");
  return world.sessionsKept;
};

// What a scenario names: its accounts by a name, each given an id the first
// time it is named, and its sessions by a name, each held under the id
// starting it answered. Kept here rather than on the world, since nothing
// outside this feature asks for them.
interface Named {
  readonly accounts: Map<string, AccountId>;
  readonly sessions: Map<string, string>;
  // What the last reading answered, once one has been made: the account, or
  // undefined for nobody.
  read?: { readonly account: AccountId | undefined };
  // What ending an id that is not a session's came to: undefined when nothing
  // was thrown.
  ended?: { readonly refusal: unknown };
}

const named = new WeakMap<SpecWorld, Named>();

const namedOf = (world: SpecWorld): Named => {
  let found = named.get(world);
  if (found === undefined) {
    found = { accounts: new Map(), sessions: new Map() };
    named.set(world, found);
  }
  return found;
};

const accountNamed = (world: SpecWorld, name: string): AccountId => {
  const { accounts } = namedOf(world);
  let account = accounts.get(name);
  if (account === undefined) {
    account = AccountId.create();
    accounts.set(name, account);
  }
  return account;
};

const sessionNamed = (world: SpecWorld, name: string): string => {
  const id = namedOf(world).sessions.get(name);
  assert.ok(id !== undefined, `No session "${name}" was started.`);
  return id;
};

const at = (moment: string): ReadOnlyDate =>
  ReadOnlyDate.from(new Date(moment));

const read = async (
  world: SpecWorld,
  id: string,
  moment: string,
): Promise<void> => {
  const account = await world.asARequest(() =>
    storeOf(world).readerOf(id, at(moment)),
  );
  namedOf(world).read = { account };
};

// Starting --------------------------------------------------------------------------

Given(
  "{string} has a session {string} started at {string}",
  async function (
    this: SpecWorld,
    accountName: string,
    sessionName: string,
    moment: string,
  ) {
    const account = accountNamed(this, accountName);
    const id = await this.asARequest(() =>
      storeOf(this).start(account, at(moment)),
    );
    namedOf(this).sessions.set(sessionName, id);
  },
);

Then(
  "the sessions {string} and {string} are held under different ids",
  function (this: SpecWorld, first: string, second: string) {
    assert.notEqual(sessionNamed(this, first), sessionNamed(this, second));
  },
);

// Reading ---------------------------------------------------------------------------

// A session read beforehand is one that has been used, which is what its last
// use is.
Given(
  "the session {string} was read at {string}",
  async function (this: SpecWorld, sessionName: string, moment: string) {
    await read(this, sessionNamed(this, sessionName), moment);
  },
);

When(
  "the session {string} is read at {string}",
  async function (this: SpecWorld, sessionName: string, moment: string) {
    await read(this, sessionNamed(this, sessionName), moment);
  },
);

When(
  "the id {string} is read at {string}",
  async function (this: SpecWorld, id: string, moment: string) {
    await read(this, id, moment);
  },
);

const lastRead = (world: SpecWorld): AccountId | undefined => {
  const last = namedOf(world).read;
  assert.ok(last !== undefined, "No session has been read.");
  return last.account;
};

Then("it signs in {string}", function (this: SpecWorld, accountName: string) {
  const account = lastRead(this);
  assert.ok(account !== undefined, "It signs in nobody.");
  assert.ok(
    account.equals(accountNamed(this, accountName)),
    `It signs in ${account.value}.`,
  );
});

Then("it signs in nobody", function (this: SpecWorld) {
  const account = lastRead(this);
  assert.equal(account, undefined, `It signs in ${account?.value}.`);
});

// Ending ----------------------------------------------------------------------------

Given(
  "the session {string} has been ended",
  async function (this: SpecWorld, sessionName: string) {
    const id = sessionNamed(this, sessionName);
    await this.asARequest(() => storeOf(this).end(id));
  },
);

// Whatever ending it threw is kept rather than failing the step, so that the
// scenario can say it threw nothing in a step of its own.
When("the id {string} is ended", async function (this: SpecWorld, id: string) {
  try {
    await this.asARequest(() => storeOf(this).end(id));
    namedOf(this).ended = { refusal: undefined };
  } catch (refusal) {
    namedOf(this).ended = { refusal };
  }
});

Then("ending it was not refused", function (this: SpecWorld) {
  const ended = namedOf(this).ended;
  assert.ok(ended !== undefined, "Nothing has been ended.");
  assert.equal(ended.refusal, undefined);
});

Given(
  "every session of {string} has been ended",
  async function (this: SpecWorld, accountName: string) {
    const account = accountNamed(this, accountName);
    await this.asARequest(() => storeOf(this).endEveryOneFor(account));
  },
);
