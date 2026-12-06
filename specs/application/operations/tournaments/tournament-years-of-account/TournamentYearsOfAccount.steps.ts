import { When } from "@cucumber/cucumber";

import { TournamentYearsOfAccount } from "../../../../../src/application/operations/tournaments/TournamentYearsOfAccount.js";
import { AccountId } from "../../../../../src/domain/aggregates/accounts/AccountId.js";
import type { SpecWorld } from "../../../../support/world.js";
import { accountFor, ask, heldAccount } from "../aRequest.js";

// The steps saying what the years answered are, and that none is, are
// TournamentYears.steps.ts's, which read the same answer: a list of years.

// The account is named by its id, as the session holds it, so the steps for
// an address find the id first.
const askAs = async (
  world: SpecWorld,
  account: string,
  website = "croquetscores.com",
): Promise<void> => {
  await ask(world, new TournamentYearsOfAccount(account, website));
};

When(
  "the years of the tournaments of the account for {string} are asked for",
  async function (this: SpecWorld, address: string) {
    await askAs(this, (await accountFor(this, address)).value);
  },
);

When(
  "the years of the tournaments of the account for {string} on {string} are asked for",
  async function (this: SpecWorld, address: string, website: string) {
    await askAs(this, (await accountFor(this, address)).value, website);
  },
);

// A forgotten account is no longer found by its address, so it is named by
// the id taken hold of before it was forgotten.
When(
  "the years of the tournaments of the account taken hold of are asked for",
  async function (this: SpecWorld) {
    await askAs(this, heldAccount(this));
  },
);

When(
  "the years of the tournaments of the account written as {string} are asked for",
  async function (this: SpecWorld, written: string) {
    await askAs(this, written);
  },
);

When(
  "the years of the tournaments of an account there is not are asked for",
  async function (this: SpecWorld) {
    await askAs(this, AccountId.create().value);
  },
);

// What a caller that did not check its types could send: a number where the
// account's id goes.
When(
  "the years of the tournaments of an account are asked for by something that is not text",
  async function (this: SpecWorld) {
    // The query refuses itself as it is made, before anything is asked.
    this.answer = undefined;
    this.failure = undefined;
    try {
      await askAs(this, 7 as unknown as string);
    } catch (failure) {
      this.failure = failure;
    }
  },
);
