// What a manager asks of the website's own interface for a tournament's teams,
// their players and their tests, and what they change in them
// (tournamentTeams.feature).
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../../support/world.js";
import { told } from "../../v1/apiOfApps.js";
import { within } from "../advantage/apiScene.js";
import { bare } from "../../v1/permissions/permissions.steps.js";
import { askedAsCaller, listOf } from "../asCaller.js";

const partOf = (id: string): string => id.slice(id.indexOf("/") + 1);

// An id of the right kind that nothing was ever made with.
const nobody = "00000000-0000-4000-8000-000000000001";

const tournamentAt = (world: WebWorld, tournament: string): string =>
  `/api/site/tournaments/${bare(world, tournament)}`;

const teamPart = (
  world: WebWorld,
  tournament: string,
  team: string,
): string => {
  const found = world.teams.get(within(tournament, team));
  assert.ok(found !== undefined, `No team called ${team} in ${tournament}.`);
  return partOf(found.id);
};

const teamKept = (
  w: WebWorld,
  tournament: string,
  team: string,
): { id: string; shortName: string } => {
  const found = w.teams.get(within(tournament, team));
  assert.ok(found !== undefined, `No team called ${team} in ${tournament}.`);
  return found;
};

const teamPlayerPart = (
  world: WebWorld,
  tournament: string,
  player: string,
): string => {
  const id = world.teamPlayers.get(within(tournament, player));
  assert.ok(id !== undefined, `No team player called ${player}.`);
  return partOf(id);
};

// ---- The teams

interface TeamListed {
  name: string;
  shortName: string;
  flag?: unknown;
  slug: string;
  archived: boolean;
  inATest: boolean;
}

const teamsOf = (world: WebWorld): readonly TeamListed[] =>
  listOf(world, "teams") as readonly TeamListed[];

const teamListed = (world: WebWorld, name: string): TeamListed => {
  const found = teamsOf(world).find((each) => each.name === name);
  assert.ok(found !== undefined, `"${name}" is not listed.`);
  return found;
};

When(
  "the teams of the tournament {string} are asked for",
  async function (this: WebWorld, tournament: string) {
    await askedAsCaller(this, `${tournamentAt(this, tournament)}/teams`);
  },
);

When(
  "the teams of a tournament that is not there are listed",
  async function (this: WebWorld) {
    await askedAsCaller(this, `/api/site/tournaments/${nobody}/teams`);
  },
);

Then("the teams listed hold {string}", function (this: WebWorld, name: string) {
  teamListed(this, name);
});

Then(
  "the teams listed hold {string} before {string}",
  function (this: WebWorld, first: string, second: string) {
    const names = teamsOf(this).map((each) => each.name);
    assert.ok(names.includes(first) && names.includes(second));
    assert.ok(names.indexOf(first) < names.indexOf(second));
  },
);

Then("no teams are listed", function (this: WebWorld) {
  assert.deepEqual(teamsOf(this), []);
});

Then(
  "the team {string} listed is known for short as {string}",
  function (this: WebWorld, name: string, shortName: string) {
    assert.equal(teamListed(this, name).shortName, shortName);
  },
);

Then(
  "the team {string} listed is found at {string}",
  function (this: WebWorld, name: string, slug: string) {
    assert.equal(teamListed(this, name).slug, slug);
  },
);

Then(
  /^the team "([^"]*)" listed plays in (a|no) test$/,
  function (this: WebWorld, name: string, which: string) {
    assert.equal(teamListed(this, name).inATest, which === "a");
  },
);

Then(
  "the team {string} listed flies a flag",
  function (this: WebWorld, name: string) {
    assert.ok(teamListed(this, name).flag !== undefined);
  },
);

Then(
  "the team {string} listed is archived",
  function (this: WebWorld, name: string) {
    assert.equal(teamListed(this, name).archived, true);
  },
);

// ---- Correcting a team

const teamCalled = new WeakMap<WebWorld, string>();

Given(
  "the team is to be called {string}",
  function (this: WebWorld, name: string) {
    teamCalled.set(this, name);
  },
);

const correctTeam = async (
  world: WebWorld,
  tournament: string,
  part: string,
  called: string,
  shortName: string,
): Promise<void> => {
  const { shortName: said, ...rest } = world.ofTheNextTeam as {
    shortName?: string;
  };
  await told(world, "PUT", `${tournamentAt(world, tournament)}/teams/${part}`, {
    name: teamCalled.get(world) ?? called,
    shortName: said ?? shortName,
    ...rest,
  });
};

When(
  "the team {string} of {string} is corrected",
  async function (this: WebWorld, team: string, tournament: string) {
    await correctTeam(
      this,
      tournament,
      teamPart(this, tournament, team),
      team,
      teamKept(this, tournament, team).shortName,
    );
  },
);

When(
  "a team that is not there is corrected in {string}",
  async function (this: WebWorld, tournament: string) {
    await correctTeam(this, tournament, nobody, "Nobody", "NOB");
  },
);

// ---- A team's players

interface TeamPlayerListed {
  name: string;
  worldRankingName?: string;
  hasPlayed: boolean;
}

const teamPlayersOf = (world: WebWorld): readonly TeamPlayerListed[] =>
  listOf(world, "players") as readonly TeamPlayerListed[];

const teamPlayerListed = (world: WebWorld, name: string): TeamPlayerListed => {
  const found = teamPlayersOf(world).find((each) => each.name === name);
  assert.ok(found !== undefined, `"${name}" is not listed.`);
  return found;
};

When(
  "the players of the team {string} of {string} are asked for",
  async function (this: WebWorld, team: string, tournament: string) {
    await askedAsCaller(
      this,
      `${tournamentAt(this, tournament)}/teams/${teamPart(this, tournament, team)}/players`,
    );
  },
);

When(
  "the players of a team that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(
      this,
      `${tournamentAt(this, "Spring Tests")}/teams/${nobody}/players`,
    );
  },
);

When(
  "the players of a team of a tournament that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(
      this,
      `/api/site/tournaments/${nobody}/teams/${nobody}/players`,
    );
  },
);

Then(
  "the team's players listed hold {string}",
  function (this: WebWorld, name: string) {
    teamPlayerListed(this, name);
  },
);

Then(
  "the team's players listed do not hold {string}",
  function (this: WebWorld, name: string) {
    assert.ok(!teamPlayersOf(this).some((each) => each.name === name));
  },
);

Then(
  "the team's players listed hold {string} before {string}",
  function (this: WebWorld, first: string, second: string) {
    const names = teamPlayersOf(this).map((each) => each.name);
    assert.ok(names.includes(first) && names.includes(second));
    assert.ok(names.indexOf(first) < names.indexOf(second));
  },
);

Then(
  "the team's player {string} listed has not played",
  function (this: WebWorld, name: string) {
    assert.equal(teamPlayerListed(this, name).hasPlayed, false);
  },
);

Then(
  "the team's player {string} listed is known to the world rankings as {string}",
  function (this: WebWorld, name: string, known: string) {
    assert.equal(teamPlayerListed(this, name).worldRankingName, known);
  },
);

// ---- Correcting a team's player

const teamPlayerCalled = new WeakMap<WebWorld, string>();

Given(
  "the team's player is to be called {string}",
  function (this: WebWorld, name: string) {
    teamPlayerCalled.set(this, name);
  },
);

const correctTeamPlayer = async (
  world: WebWorld,
  tournament: string,
  team: string,
  part: string,
  called: string,
): Promise<void> => {
  await told(
    world,
    "PUT",
    `${tournamentAt(world, tournament)}/teams/${teamPart(world, tournament, team)}/players/${part}`,
    { name: teamPlayerCalled.get(world) ?? called },
  );
};

When(
  "the team's player {string} of {string} in {string} is corrected",
  async function (
    this: WebWorld,
    player: string,
    team: string,
    tournament: string,
  ) {
    await correctTeamPlayer(
      this,
      tournament,
      team,
      teamPlayerPart(this, tournament, player),
      player,
    );
  },
);

When(
  "a team's player who is not there is corrected in {string} of {string}",
  async function (this: WebWorld, team: string, tournament: string) {
    await correctTeamPlayer(this, tournament, team, nobody, "Nobody");
  },
);

// ---- The world ranking name of a team's player

const rankingNames = new WeakMap<WebWorld, string>();

Given(
  "the world ranking name to set for a team's player is {string}",
  function (this: WebWorld, name: string) {
    rankingNames.set(this, name);
  },
);

When(
  "the world ranking name of the team's player {string} of {string} in {string} is changed",
  async function (
    this: WebWorld,
    player: string,
    team: string,
    tournament: string,
  ) {
    await told(
      this,
      "PUT",
      `${tournamentAt(this, tournament)}/teams/${teamPart(this, tournament, team)}/players/${teamPlayerPart(this, tournament, player)}/world-ranking-name`,
      { worldRankingName: rankingNames.get(this) ?? "" },
    );
  },
);

// ---- Correcting a test

interface TestChange {
  expectedMatches?: number;
  starts?: string;
  finishes?: string;
  between?: [string, string];
}
const testChanges = new WeakMap<WebWorld, TestChange>();
const testChangeOf = (world: WebWorld): TestChange => {
  let found = testChanges.get(world);
  if (found === undefined) {
    found = {};
    testChanges.set(world, found);
  }
  return found;
};

Given(
  "the test is to expect {int} matches",
  function (this: WebWorld, matches: number) {
    testChangeOf(this).expectedMatches = matches;
  },
);

Given(
  "the test is to start on {string} and finish on {string}",
  function (this: WebWorld, starts: string, finishes: string) {
    Object.assign(testChangeOf(this), { starts, finishes });
  },
);

Given(
  "the test is to be between {string} and {string}",
  function (this: WebWorld, first: string, second: string) {
    testChangeOf(this).between = [first, second];
  },
);

const correctTest = async (
  world: WebWorld,
  tournament: string,
  part: string,
  request: Record<string, unknown>,
): Promise<void> => {
  const { expectedMatches, starts, finishes, between } = testChangeOf(world);
  await told(world, "PUT", `${tournamentAt(world, tournament)}/tests/${part}`, {
    ...request,
    ...(expectedMatches === undefined ? {} : { expectedMatches }),
    ...(starts === undefined ? {} : { starts }),
    ...(finishes === undefined ? {} : { finishes }),
    ...(between === undefined
      ? {}
      : {
          firstTeam: teamPart(world, tournament, between[0]),
          secondTeam: teamPart(world, tournament, between[1]),
        }),
  });
};

When(
  "the test {string} of {string} is corrected",
  async function (this: WebWorld, test: string, tournament: string) {
    const kept = this.tests.get(within(tournament, test));
    assert.ok(kept !== undefined, `No test called ${test}.`);
    await correctTest(this, tournament, partOf(kept.id), {
      ...kept.request,
      firstTeam: partOf(String(kept.request["firstTeam"])),
      secondTeam: partOf(String(kept.request["secondTeam"])),
    });
  },
);

When(
  "a test that is not there is corrected in {string}",
  async function (this: WebWorld, tournament: string) {
    await correctTest(this, tournament, nobody, {
      firstTeam: teamPart(this, tournament, "Australia"),
      secondTeam: teamPart(this, tournament, "England"),
      starts: "2026-10-03",
      finishes: "2026-10-03",
      expectedMatches: 1,
      bestOf: 1,
    });
  },
);

interface CompetitionListed {
  kind: string;
  expectedMatches?: number;
  teams?: { name: string }[];
}

Then(
  "the test between {string} and {string} listed expects {int} matches",
  function (this: WebWorld, first: string, second: string, matches: number) {
    const found = (listOf(this, "competitions") as CompetitionListed[]).find(
      (each) =>
        each.kind === "test" &&
        each.teams?.[0]?.name === first &&
        each.teams[1]?.name === second,
    );
    assert.ok(found !== undefined, "That test is not listed.");
    assert.equal(found.expectedMatches, matches);
  },
);
