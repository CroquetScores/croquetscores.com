// What stands behind "a record of password reset askings": the Postgres one,
// on the scenario's own database, with its askings made the way a request
// being served makes them.
//
// Here rather than beside the feature because the feature is the
// application's, and an application spec may name nothing from infrastructure.
import { Given } from "@cucumber/cucumber";

import { PostgresPasswordResetAskings } from "../../../src/infrastructure/database/PostgresPasswordResetAskings.js";
import type { SpecWorld } from "../../support/world.js";
import { unitOfWorkOf } from "./transactions.js";

Given("a record of password reset askings", function (this: SpecWorld) {
  const unitOfWork = unitOfWorkOf(this);
  this.passwordResetAskings = new PostgresPasswordResetAskings(unitOfWork);
  // Each asking in a transaction of its own, as a request being served has
  // one: the lock an asking is counted under is the transaction's, so two at
  // once have to be two, or the second would not be waiting on the first.
  this.asARequest = (work) => unitOfWork.inTransaction(work);
});
