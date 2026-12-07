// What stands behind "a record of failed sign ins": the Postgres one, on the
// scenario's own database, with its attempts counted the way a request being
// served counts them.
//
// Here rather than beside the feature because the feature is the
// application's, and an application spec may name nothing from infrastructure.
import { Given } from "@cucumber/cucumber";

import { PostgresFailedSignIns } from "../../../src/infrastructure/database/PostgresFailedSignIns.js";
import type { SpecWorld } from "../../support/world.js";
import { unitOfWorkOf } from "./transactions.js";

Given("a record of failed sign ins", function (this: SpecWorld) {
  const unitOfWork = unitOfWorkOf(this);
  this.failedSignIns = new PostgresFailedSignIns(unitOfWork);
  // Each attempt in a transaction of its own, as the sign in page makes it:
  // the locks an attempt is counted under are the transaction's, so two at
  // once have to be two transactions, or the second would not be racing the
  // first at all.
  this.asARequest = (work) => unitOfWork.inTransaction(work);
});
