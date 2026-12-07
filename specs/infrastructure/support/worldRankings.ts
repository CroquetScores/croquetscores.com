// What stands behind "a fake of the world rankings": the reading of the
// players' lists, asking a fake of the rankings' site on a port of its own;
// the steps that say what the fake's lists hold and how it answers; the steps
// that read back the players kept, which three features share; and the steps
// that put players there for finding them by name.
//
// Here rather than in specs/support/ because it names infrastructure, and
// specs/support/ is loaded by every spec in the repository and so may not.
import { After, Given, Then } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import { Mediator } from "../../../src/application/common/Mediator.js";
import type { WorldRankingPlayersForAppsPage } from "../../../src/application/operations/world-rankings/WorldRankingPlayersForApps.js";
import { WorldRankingPlayersForAppsHandler } from "../../../src/application/operations/world-rankings/WorldRankingPlayersForAppsHandler.js";
import { WorldRankingPlayersMatchingHandler } from "../../../src/application/operations/world-rankings/WorldRankingPlayersMatchingHandler.js";
import type {
  WorldRankingLists,
  WorldRankingSport,
} from "../../../src/application/services/WorldRankingLists.js";
import { PostgresWorldRankingPlayers } from "../../../src/infrastructure/database/PostgresWorldRankingPlayers.js";
import { ReadOnlyTransactionBehaviour } from "../../../src/infrastructure/database/ReadOnlyTransactionBehaviour.js";
import { WorldRankingWebsite } from "../../../src/infrastructure/services/WorldRankingWebsite.js";
import { FakeWorldRankings } from "../services/world-ranking-website/FakeWorldRankings.js";
import type { SpecWorld } from "../../support/world.js";
import { fromOutside, unitOfWorkOf } from "./transactions.js";

/**
 * How long the scenarios' reading waits for the fake. Long enough that a fake
 * answering at once on the same machine is never too late, and short enough
 * that a scenario about lateness is over quickly.
 */
export const scenariosWaitMilliseconds = 1000;

/** A sport as the features name it, as the reading names it. */
export const sportCalled = (name: string): WorldRankingSport => {
  if (name === "association croquet") return "ac";
  if (name === "golf croquet") return "gc";
  throw new Error(`There is no world ranking list for ${name}.`);
};

/** The two sports, as a step's pattern matches them. */
export const SPORT = "(association croquet|golf croquet)";

const fakes = new WeakMap<SpecWorld, FakeWorldRankings>();

/**
 * The lists of whatever the scenario has stood up, asked for when a list is
 * read rather than when this is made: what stands the fake up is a step that
 * may come after whatever is given these, and a step may stand a reading of
 * its own up in place of the first, as holding a list back does.
 */
export const listsStoodUpBy = (world: SpecWorld): WorldRankingLists => {
  const stoodUp = (): WorldRankingLists => {
    const lists = world.worldRankingLists;
    assert.ok(lists !== undefined, "There is no fake of the world rankings.");
    return lists;
  };
  return {
    associationCroquetPlayers: () => stoodUp().associationCroquetPlayers(),
    golfCroquetPlayers: () => stoodUp().golfCroquetPlayers(),
  };
};

export const fakeRankingsOf = (world: SpecWorld): FakeWorldRankings => {
  const fake = fakes.get(world);
  assert.ok(fake !== undefined, "There is no fake of the world rankings.");
  return fake;
};

Given("a fake of the world rankings", async function (this: SpecWorld) {
  const fake = await FakeWorldRankings.start();
  fakes.set(this, fake);
  this.worldRankingLists = new WorldRankingWebsite(
    fake.addresses,
    scenariosWaitMilliseconds,
  );
  // Stopped before anything else the scenario opened on its database is
  // closed, where it has one: an application still waiting on a list the
  // fake is holding back would otherwise wait out the reading's time before
  // it closed. Stopped by the After hook below where there is no database.
  if (this.pool !== undefined) {
    this.closeBeforeDropping.unshift(() => fake.stop());
  }
});

After(async function (this: SpecWorld) {
  await fakes.get(this)?.stop();
});

Given(
  new RegExp(`^the ${SPORT} list names "([^"]*)"$`),
  function (this: SpecWorld, sport: string, fullName: string) {
    fakeRankingsOf(this).names(sportCalled(sport), fullName);
  },
);

// A golf croquet player of the country the scenario says, which is how two
// players of one name are told apart.
Given(
  /^the golf croquet list names "([^"]*)" from "([^"]*)"$/,
  function (this: SpecWorld, fullName: string, country: string) {
    fakeRankingsOf(this).names("gc", fullName, country);
  },
);

// A second player of the same name, with a number of its own, which is what a
// list that gives one name to two players is.
Given(
  new RegExp(
    `^the ${SPORT} list names "([^"]*)" again with another world ranking number$`,
  ),
  function (this: SpecWorld, sport: string, fullName: string) {
    fakeRankingsOf(this).names(sportCalled(sport), fullName);
  },
);

Given(
  new RegExp(
    `^the ${SPORT} list names the player who was "([^"]*)" as "([^"]*)"$`,
  ),
  function (this: SpecWorld, sport: string, was: string, now: string) {
    fakeRankingsOf(this).renames(sportCalled(sport), was, now);
  },
);

Given(
  new RegExp(`^the ${SPORT} list no longer names "([^"]*)"$`),
  function (this: SpecWorld, sport: string, fullName: string) {
    fakeRankingsOf(this).noLongerNames(sportCalled(sport), fullName);
  },
);

Given(
  new RegExp(`^the ${SPORT} list has the line "([^"]*)"$`),
  function (this: SpecWorld, sport: string, line: string) {
    fakeRankingsOf(this).has(sportCalled(sport), line);
  },
);

Given(
  new RegExp(`^the ${SPORT} list has an empty line$`),
  function (this: SpecWorld, sport: string) {
    fakeRankingsOf(this).has(sportCalled(sport), "");
  },
);

// Nothing like either sport's lines, so that it is refused whichever list it
// is on.
Given(
  new RegExp(`^the ${SPORT} list has a line that cannot be read$`),
  function (this: SpecWorld, sport: string) {
    fakeRankingsOf(this).has(sportCalled(sport), "not a line of the list");
  },
);

// A whole golf croquet line, with its surname spelled in Latin-1, as a list
// saved in the wrong encoding would spell it: "Méndez", whose é is one byte
// that UTF-8 never begins a character with.
Given(
  new RegExp(`^the ${SPORT} list has a line that is not UTF-8$`),
  function (this: SpecWorld, sport: string) {
    fakeRankingsOf(this).has(
      sportCalled(sport),
      Buffer.from("1,Méndez,Ana,Ana,f,ESP,ESP,,1300,1300,,,,,0,0,0", "latin1"),
    );
  },
);

Given(
  new RegExp(`^the ${SPORT} list is empty$`),
  function (this: SpecWorld, sport: string) {
    fakeRankingsOf(this).empties(sportCalled(sport));
  },
);

Given(
  new RegExp(`^the world rankings answer the ${SPORT} list with the list$`),
  function (this: SpecWorld, sport: string) {
    fakeRankingsOf(this).answer(sportCalled(sport), "list");
  },
);

Given(
  new RegExp(`^the world rankings answer the ${SPORT} list with a failure$`),
  function (this: SpecWorld, sport: string) {
    fakeRankingsOf(this).answer(sportCalled(sport), "failure");
  },
);

Given(
  new RegExp(
    `^the world rankings answer the ${SPORT} list only after the reading has stopped waiting$`,
  ),
  function (this: SpecWorld, sport: string) {
    fakeRankingsOf(this).answer(
      sportCalled(sport),
      "late",
      scenariosWaitMilliseconds * 2,
    );
  },
);

// Held back for as long as the scenario lasts, with the reading told to wait
// longer than that, so that what is under way stays under way while the
// scenario looks at it. Stopping the fake lets go of it.
Given(
  new RegExp(`^the world rankings hold back the ${SPORT} list$`),
  function (this: SpecWorld, sport: string) {
    const fake = fakeRankingsOf(this);
    fake.answer(sportCalled(sport), "held");
    this.worldRankingLists = new WorldRankingWebsite(fake.addresses, 60_000);
  },
);

// Nothing listening is as unreachable as a site gets.
Given("the world rankings cannot be reached", async function (this: SpecWorld) {
  await fakeRankingsOf(this).stop();
});

// Read from the fake rather than from the reading in front of it, because what
// is asked is whether the site was asked anything at all.
Then("nothing was asked of the world rankings", function (this: SpecWorld) {
  assert.deepEqual(fakeRankingsOf(this).asked, []);
});

// The players kept ----------------------------------------------------------

// Written out rather than made from the sport, as the store writes them.
const TABLES: Readonly<Record<WorldRankingSport, string>> = {
  ac: "ac_world_ranking_players",
  gc: "gc_world_ranking_players",
};

/**
 * Every name kept for `sport`, as anybody would read them: from a connection
 * of its own, so that only what was committed is read.
 */
export const namesKept = (
  world: SpecWorld,
  sport: WorldRankingSport,
): Promise<string[]> =>
  fromOutside(world, async (outside) => {
    const { rows } = await outside.query<{ name: string }>(
      `select name from ${TABLES[sport]} order by name`,
    );
    return rows.map((row) => row.name);
  });

Then(
  new RegExp(`^"([^"]*)" is kept among the ${SPORT} players$`),
  async function (this: SpecWorld, fullName: string, sport: string) {
    const kept = await namesKept(this, sportCalled(sport));
    assert.ok(kept.includes(fullName), `Kept ${JSON.stringify(kept)}.`);
  },
);

Then(
  new RegExp(`^"([^"]*)" is not kept among the ${SPORT} players$`),
  async function (this: SpecWorld, fullName: string, sport: string) {
    const kept = await namesKept(this, sportCalled(sport));
    assert.ok(!kept.includes(fullName), `Kept ${JSON.stringify(kept)}.`);
  },
);

// Whether a kept player has been archived. A player not kept at all is
// neither.
const archivedAt = (
  world: SpecWorld,
  sport: WorldRankingSport,
  name: string,
): Promise<{ found: boolean; archived: boolean }> =>
  fromOutside(world, async (outside) => {
    const { rows } = await outside.query<{ archived: boolean }>(
      `select archived_at is not null as archived
         from ${TABLES[sport]} where name = $1`,
      [name],
    );
    return { found: rows.length > 0, archived: rows[0]?.archived === true };
  });

Then(
  new RegExp(`^"([^"]*)" is archived among the ${SPORT} players$`),
  async function (this: SpecWorld, name: string, sport: string) {
    assert.deepEqual(await archivedAt(this, sportCalled(sport), name), {
      found: true,
      archived: true,
    });
  },
);

Then(
  new RegExp(`^"([^"]*)" is not archived among the ${SPORT} players$`),
  async function (this: SpecWorld, name: string, sport: string) {
    assert.deepEqual(await archivedAt(this, sportCalled(sport), name), {
      found: true,
      archived: false,
    });
  },
);

Then(
  new RegExp(`^(\\d+) ${SPORT} players? (?:is|are) kept$`),
  async function (this: SpecWorld, count: string, sport: string) {
    const kept = await namesKept(this, sportCalled(sport));
    assert.equal(kept.length, Number(count), `Kept ${JSON.stringify(kept)}.`);
  },
);

// A player straight into a sport's table, with the next number and an
// identifier of its own, which nothing here is about, and from England where
// the sport has countries.
const putIn = async (
  world: SpecWorld,
  sport: WorldRankingSport,
  name: string,
): Promise<void> => {
  const identifier =
    sport === "ac" ? "ac_world_ranking_id" : "gc_world_ranking_id";
  await world.database.query(
    `insert into ${TABLES[sport]}
       (${identifier}, world_ranking_id, name, changed_at${sport === "gc" ? ", country" : ""})
     select '${sport}-world-ranking-id/' || gen_random_uuid(),
            coalesce(max(world_ranking_id), 0) + 1, $1, now()${sport === "gc" ? ", 'england'" : ""}
       from ${TABLES[sport]}
      where not exists (select 1 from ${TABLES[sport]} where name = $1)`,
    [name],
  );
};

// The players a scenario says are kept, put straight into the tables, as an
// import would have left them: what is found among them is the scenario's
// subject, not how they came to be there.
Given(
  new RegExp(`^the ${SPORT} players include "([^"]*)"$`),
  async function (this: SpecWorld, sport: string, name: string) {
    await putIn(this, sportCalled(sport), name);
  },
);

// Each with a first name of its own, so that every one is a different name.
Given(
  new RegExp(
    `^the ${SPORT} players include (\\d+) players with the surname "([^"]*)"$`,
  ),
  async function (
    this: SpecWorld,
    sport: string,
    count: number,
    surname: string,
  ) {
    for (let each = 1; each <= Number(count); each += 1) {
      await putIn(this, sportCalled(sport), `Player${String(each)} ${surname}`);
    }
  },
);

// The query behind the player dialogs' offers, as the application stands it
// up: in a read-only transaction, over the tables the import keeps.
Given(
  "the application's finding of world ranking players",
  function (this: SpecWorld) {
    const unitOfWork = unitOfWorkOf(this);
    const mediator = new Mediator();
    mediator.addQueryBehaviour(new ReadOnlyTransactionBehaviour(unitOfWork));
    mediator.handleQuery(
      new WorldRankingPlayersMatchingHandler(
        new PostgresWorldRankingPlayers(unitOfWork),
      ),
    );
    this.mediator = mediator;
  },
);

// The column each table keeps the site's own identifier in, written out as
// the tables are.
const IDENTIFIERS: Readonly<Record<WorldRankingSport, string>> = {
  ac: "ac_world_ranking_id",
  gc: "gc_world_ranking_id",
};

// A golf croquet player from the country the scenario says, with the next
// number, whether or not a player of that name is kept already: a name and a
// country are what tell two golf croquet players apart.
Given(
  /^the golf croquet players include "([^"]*)" from "([^"]*)"$/,
  async function (this: SpecWorld, name: string, country: string) {
    await this.database.query(
      `insert into gc_world_ranking_players
         (gc_world_ranking_id, world_ranking_id, name, changed_at, country)
       select 'gc-world-ranking-id/' || gen_random_uuid(),
              coalesce(max(world_ranking_id), 0) + 1, $1, now(), $2
         from gc_world_ranking_players`,
      [name, country],
    );
  },
);

// One thing of a player already put in, changed straight in the table, as an
// import would have left it. The column is written out by the step and never
// taken from the scenario.
const setOf = async (
  world: SpecWorld,
  sport: string,
  name: string,
  column: string,
  value: unknown,
): Promise<void> => {
  const { rowCount } = await world.database.query(
    `update ${TABLES[sportCalled(sport)]} set ${column} = $2 where name = $1`,
    [name, value],
  );
  assert.equal(rowCount, 1, `${name} is not kept just once.`);
};

Given(
  new RegExp(`^the ${SPORT} player "([^"]*)" last changed at "([^"]*)"$`),
  async function (this: SpecWorld, sport: string, name: string, at: string) {
    await setOf(this, sport, name, "changed_at", at);
  },
);

Given(
  new RegExp(`^the ${SPORT} player "([^"]*)" was archived at "([^"]*)"$`),
  async function (this: SpecWorld, sport: string, name: string, at: string) {
    await setOf(this, sport, name, "archived_at", at);
  },
);

Given(
  new RegExp(`^the ${SPORT} player "([^"]*)" is from "([^"]*)"$`),
  async function (
    this: SpecWorld,
    sport: string,
    name: string,
    country: string,
  ) {
    await setOf(this, sport, name, "country", country);
  },
);

Given(
  new RegExp(
    `^the ${SPORT} player "([^"]*)" has the world ranking number (\\d+)$`,
  ),
  async function (
    this: SpecWorld,
    sport: string,
    name: string,
    number: string,
  ) {
    await setOf(this, sport, name, "world_ranking_id", Number(number));
  },
);

// An app's list of a sport's players, as the application stands it up: in a
// read-only transaction, over the tables the import keeps.
Given(
  "the application's world ranking players for apps",
  function (this: SpecWorld) {
    const unitOfWork = unitOfWorkOf(this);
    const mediator = new Mediator();
    mediator.addQueryBehaviour(new ReadOnlyTransactionBehaviour(unitOfWork));
    mediator.handleQuery(
      new WorldRankingPlayersForAppsHandler(
        new PostgresWorldRankingPlayers(unitOfWork),
      ),
    );
    this.mediator = mediator;
  },
);

// Here rather than beside the asking, since what the site keeps for a player is
// read back from the table, which only the infrastructure's steps may name.
// Read from both sports' tables, since the scenario does not say which was
// asked for: the identifier answered has to be one the site keeps for a player
// of that name.
Then(
  "the world ranking player {string} is answered with the identifier the site keeps for them",
  async function (this: SpecWorld, name: string) {
    const page = this.answer as WorldRankingPlayersForAppsPage | undefined;
    const answered = page?.players.find((player) => player.name === name);
    assert.ok(answered !== undefined, `${name} is not answered.`);
    const kept = await fromOutside(this, async (outside) => {
      const { rows } = await outside.query<{ id: string }>(
        `select ${IDENTIFIERS.ac} as id from ${TABLES.ac} where name = $1
         union all
         select ${IDENTIFIERS.gc} as id from ${TABLES.gc} where name = $1`,
        [name],
      );
      return rows.map((row) => row.id);
    });
    assert.ok(kept.includes(answered.id), `Kept ${JSON.stringify(kept)}.`);
  },
);

// The path the fake serves golf croquet's list at, as the real site does.
Then(
  new RegExp(`^the ${SPORT} list was not asked for$`),
  function (this: SpecWorld, sport: string) {
    const { ac, gc } = fakeRankingsOf(this).addresses;
    const path = new URL(sportCalled(sport) === "ac" ? ac : gc).pathname;
    assert.ok(
      !fakeRankingsOf(this).asked.includes(path),
      `Asked for ${JSON.stringify(fakeRankingsOf(this).asked)}.`,
    );
  },
);

// The reading failing as the site itself fails, which is not a list refused:
// what a broken connection to the database or a mistake in the code would do.
const readings = new WeakMap<SpecWorld, WorldRankingLists>();

Given("the reading of the rankings' lists breaks", function (this: SpecWorld) {
  const before = this.worldRankingLists;
  assert.ok(before !== undefined, "There is no fake of the world rankings.");
  readings.set(this, before);
  const broken = (): Promise<never> =>
    Promise.reject(new Error("The reading broke."));
  this.worldRankingLists = {
    associationCroquetPlayers: broken,
    golfCroquetPlayers: broken,
  };
});

Given(
  "the reading of the rankings' lists is mended",
  function (this: SpecWorld) {
    this.worldRankingLists = readings.get(this);
  },
);
