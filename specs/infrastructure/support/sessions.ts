// What stands behind "a store of sessions": the Postgres one, on the scenario's
// own database, with each call made the way a request being served makes it.
//
// Here rather than beside the feature because the feature is the
// application's, and an application spec may name nothing from infrastructure.
import { Given } from "@cucumber/cucumber";

import { PostgresSessions } from "../../../src/infrastructure/database/PostgresSessions.js";
import type { SpecWorld } from "../../support/world.js";
import { unitOfWorkOf } from "./transactions.js";

Given("a store of sessions", function (this: SpecWorld) {
  const unitOfWork = unitOfWorkOf(this);
  this.sessionsKept = new PostgresSessions(unitOfWork);
  // The store asks for the connection of the request it is serving, which only
  // a transaction of the unit of work gives it.
  this.asARequest = (work) => unitOfWork.inTransaction(work);
});
