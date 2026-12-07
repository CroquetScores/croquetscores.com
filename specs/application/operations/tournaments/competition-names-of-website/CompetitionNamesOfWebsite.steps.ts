import { When } from "@cucumber/cucumber";

import { CompetitionNamesOfWebsite } from "../../../../../src/application/operations/tournaments/CompetitionNamesOfWebsite.js";
import type { TournamentId } from "../../../../../src/domain/aggregates/tournaments/primitives/TournamentId.js";
import type { SpecWorld } from "../../../../support/world.js";
import {
  inHandOf,
  noTournament,
  scenarioOf,
  tournamentNamed,
} from "../aRequest.js";

// What was answered is asked about by the steps of the names of a website's
// tournaments, in TournamentNamesOfWebsite.steps.ts, which read the answer the
// same way.

// Asked with nobody signed in, as the names are of the website's public pages,
// of the website the request came to.
const ask = async (
  world: SpecWorld,
  tournament: TournamentId,
): Promise<void> => {
  const website = scenarioOf(world).website ?? "croquetscores.com";
  try {
    world.answer = await inHandOf(world).ask(
      new CompetitionNamesOfWebsite(website, tournament.value),
    );
  } catch (failure) {
    world.failure = failure;
  }
};

When(
  "the names of competitions are asked for, to name one in {string}",
  async function (this: SpecWorld, name: string) {
    await ask(this, tournamentNamed(this, name));
  },
);

When(
  "the names of competitions are asked for, to name one in a tournament there is not",
  async function (this: SpecWorld) {
    await ask(this, noTournament());
  },
);
