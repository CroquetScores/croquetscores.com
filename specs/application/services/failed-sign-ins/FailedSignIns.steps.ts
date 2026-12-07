import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type {
  FailedSignIns,
  MostAnHour,
  SignInAttempt,
} from "../../../../src/application/services/FailedSignIns.js";
import { ReadOnlyDate } from "../../../../src/domain/common/ReadOnlyDate.js";
import type { SpecWorld } from "../../../support/world.js";

// What stands behind "a record of failed sign ins" is decided by the steps of
// whatever implements it (specs/infrastructure/), since this feature is
// written for any record and these steps may name none.
const recordOf = (world: SpecWorld): FailedSignIns => {
  assert.ok(
    world.failedSignIns !== undefined,
    "There is no record of failed sign ins.",
  );
  return world.failedSignIns;
};

// What a scenario carries from one step to the next: the limits it set, and
// what came of each attempt it made, in order.
interface Counting {
  byEmailAddress?: number;
  byIpAddress?: number;
  attempts: SignInAttempt[];
}

const counting = new WeakMap<SpecWorld, Counting>();

const countingOf = (world: SpecWorld): Counting => {
  const found = counting.get(world);
  if (found !== undefined) return found;
  const made: Counting = { attempts: [] };
  counting.set(world, made);
  return made;
};

const mostAnHourOf = (world: SpecWorld): MostAnHour => {
  const { byEmailAddress, byIpAddress } = countingOf(world);
  assert.ok(
    byEmailAddress !== undefined,
    "No limit has been set for an email address.",
  );
  assert.ok(byIpAddress !== undefined, "No limit has been set for an address.");
  return { byEmailAddress, byIpAddress };
};

const momentOf = (world: SpecWorld): ReadOnlyDate => {
  assert.ok(world.moment !== undefined, "No moment has been named.");
  return ReadOnlyDate.from(world.moment);
};

// Made as the sign in page makes one: whatever an attempt needs around it is
// whatever put the record there, and the steps ask for it the same way
// wherever they run.
const attempt = async (
  world: SpecWorld,
  emailAddress: string,
  ipAddress: string,
  at: ReadOnlyDate,
): Promise<void> => {
  const made = await world.asARequest(() =>
    recordOf(world).attempt(emailAddress, ipAddress, at, mostAnHourOf(world)),
  );
  countingOf(world).attempts.push(made);
};

// The last attempt the scenario made, which is the one it is asking about.
const lastAttempt = (world: SpecWorld): SignInAttempt => {
  const made = countingOf(world).attempts.at(-1);
  assert.ok(made !== undefined, "No attempt has been made.");
  return made;
};

// The limits ------------------------------------------------------------------------

Given(
  "at most {int} attempts an hour as one email address",
  function (this: SpecWorld, most: number) {
    countingOf(this).byEmailAddress = most;
  },
);

Given(
  "at most {int} attempts an hour from one address",
  function (this: SpecWorld, most: number) {
    countingOf(this).byIpAddress = most;
  },
);

// What has happened already -----------------------------------------------------------

Given(
  "an attempt was made as {string} from {string}",
  async function (this: SpecWorld, emailAddress: string, ipAddress: string) {
    await attempt(this, emailAddress, ipAddress, momentOf(this));
  },
);

Given(
  "an attempt was made as {string} from {string} at {string}",
  async function (
    this: SpecWorld,
    emailAddress: string,
    ipAddress: string,
    moment: string,
  ) {
    await attempt(
      this,
      emailAddress,
      ipAddress,
      ReadOnlyDate.from(new Date(moment)),
    );
  },
);

Given("that attempt worked", async function (this: SpecWorld) {
  const { written } = lastAttempt(this);
  assert.ok(written !== undefined, "That attempt was not written down.");
  await this.asARequest(() => recordOf(this).itWorked(written));
});

// Attempting ------------------------------------------------------------------------------

When(
  "an attempt is made as {string} from {string}",
  async function (this: SpecWorld, emailAddress: string, ipAddress: string) {
    await attempt(this, emailAddress, ipAddress, momentOf(this));
  },
);

// Each as a request of its own, the second made once the first has been
// counted and before the first is over, so that the second meets the first's
// attempt before it is anybody's to see: only counting that holds the two of
// them can tell the second there is no room left. Made side by side and left to
// chance, the first was over before the second had counted, and the scenario
// passed with nothing held at all.
When(
  "two attempts are made at once as {string} from {string}",
  async function (this: SpecWorld, emailAddress: string, ipAddress: string) {
    const at = momentOf(this);
    const mostAnHour = mostAnHourOf(this);
    const record = recordOf(this);
    let counted: () => void = () => undefined;
    const firstCounted = new Promise<void>((resolve) => {
      counted = resolve;
    });
    const [first, second] = await Promise.all([
      this.asARequest(async () => {
        const made = await record.attempt(
          emailAddress,
          ipAddress,
          at,
          mostAnHour,
        );
        counted();
        // Held open a moment, so that the second is made while this one is
        // not yet over.
        await new Promise((resolve) => setTimeout(resolve, 200));
        return made;
      }),
      firstCounted.then(() =>
        this.asARequest(() =>
          record.attempt(emailAddress, ipAddress, at, mostAnHour),
        ),
      ),
    ]);
    countingOf(this).attempts.push(first, second);
  },
);

// What came of it ---------------------------------------------------------------------------

Then("the attempt is let through", function (this: SpecWorld) {
  assert.equal(lastAttempt(this).held, false, "It was held.");
});

Then("the attempt is held", function (this: SpecWorld) {
  assert.equal(lastAttempt(this).held, true, "It was let through.");
});

Then("the attempt is written down", function (this: SpecWorld) {
  assert.notEqual(
    lastAttempt(this).written,
    undefined,
    "It was not written down.",
  );
});

Then("nothing of the attempt is written down", function (this: SpecWorld) {
  assert.equal(lastAttempt(this).written, undefined, "It was written down.");
});

Then("one of the two is held", function (this: SpecWorld) {
  const both = countingOf(this).attempts.slice(-2);
  assert.equal(both.length, 2, "Two attempts were not made.");
  assert.deepEqual(
    both.map((made) => made.held).sort(),
    [false, true],
    "Both attempts were answered the same.",
  );
});
