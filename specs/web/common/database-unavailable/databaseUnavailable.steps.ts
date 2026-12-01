import { After, AfterAll, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { emailsFor, sessionFor } from "../../support/control.js";
import { answeredOf, askPlainly } from "../../support/plainRequests.js";
import {
  giveTheDatabaseBack,
  loggedSince,
  markTheLog,
  siteTold,
  takeTheDatabaseAway,
} from "../../support/site.js";
import type { WebWorld } from "../../support/world.js";

// The site while its database cannot be reached (`databaseUnavailable.feature`).
// The database is the run's own, taken away and given back as a database is
// lost, and the site is asked with plain requests, since what is read is what it
// sends and not how a browser draws it.

// Said literally, so that a changed wording fails the scenarios that say it.
const tryAgainLater =
  "The site cannot reach what it needs just now. Please try again later.";

// What a scenario has said of itself.
interface Scene {
  /** Where in the site's log the scenario's outage began. */
  logFrom: number;
  /** Where the site is told its emails are to be written. */
  folder: string | undefined;
}

const scenes = new WeakMap<WebWorld, Scene>();

const sceneOf = (world: WebWorld): Scene => {
  let scene = scenes.get(world);
  if (scene === undefined) {
    scene = { logFrom: markTheLog(), folder: undefined };
    scenes.set(world, scene);
  }
  return scene;
};

// The database is given back after every scenario, whatever it did, so that the
// next finds the site as it left it.
After(async function () {
  await giveTheDatabaseBack();
});

// The database -----------------------------------------------------------------

Given("the database cannot be reached", async function (this: WebWorld) {
  const scene = sceneOf(this);
  scene.logFrom = markTheLog();
  await takeTheDatabaseAway();
});

Given("the database can be reached again", async function () {
  await giveTheDatabaseBack();
});

// Who is asking ----------------------------------------------------------------

// A session the control starts for the account, which the reader's browser holds
// as the cookie: signing in is not what this is about, and a page is the one to
// say anything about it.
Given(
  "the reader is signed in as {string}",
  async function (this: WebWorld, address: string) {
    this.apiSession = await sessionFor(address);
  },
);

Then("the reader is not signed in", function (this: WebWorld) {
  assert.equal(this.apiSession, undefined, "The reader holds a session.");
});

// Asked of a page only a signed-in reader can open, since the page's own words
// do not say who is asking.
Then(
  "the reader is still signed in as {string}",
  async function (this: WebWorld, address: string) {
    await askPlainly(this, "/account/profile");
    assert.equal(
      answeredOf(this).status,
      200,
      `${address} is not signed in: ${answeredOf(this).body.slice(0, 200)}`,
    );
  },
);

When(
  "{string} signs in with the password {string}",
  async function (this: WebWorld, address: string, password: string) {
    await askPlainly(this, "/account/sign-in", {
      method: "POST",
      form: true,
      body: new URLSearchParams({ emailAddress: address, password }).toString(),
    });
    // What the browser would do with what it was given.
    const given = answeredOf(this)
      .headers.getSetCookie()
      .find((cookie) => cookie.startsWith("session="));
    if (given !== undefined) {
      this.apiSession = given.split(";")[0]!.slice("session=".length);
    }
  },
);

// Any message a signed-in reader may send is a command, which has to be recorded
// to be done.
When(
  "a message for the people who hold the site's passwords is sent",
  async function (this: WebWorld) {
    await askPlainly(this, "/api/site/emergency-access", {
      method: "POST",
      body: JSON.stringify({ message: "Somebody has come to take over." }),
    });
  },
);

// What the page and the answer say ----------------------------------------------

Then("the page says to try again later", function (this: WebWorld) {
  assert.ok(answeredOf(this).body.includes(tryAgainLater));
});

Then("the page has the site's heading", function (this: WebWorld) {
  assert.match(answeredOf(this).body, /class="site-name"/);
});

Then("the page has a way back to the home page", function (this: WebWorld) {
  assert.match(answeredOf(this).body, /<a href="\/">/);
});

// Read from the markup, since what is asked is what the site sent: each piece of
// text in the page's content, between the tags around it, has to be a phrase the
// test locale marked.
Then("every word on the page is in the test locale", function (this: WebWorld) {
  const body = answeredOf(this).body;
  const content = /<main[\s\S]*<\/main>/.exec(body)?.[0] ?? body;
  const pieces = content
    .replace(/<[^>]*>/g, "\n")
    .split("\n")
    .map((piece) => piece.trim())
    .filter((piece) => piece !== "");
  assert.ok(pieces.length > 0, "The page's content has no words in it.");
  for (const piece of pieces) {
    assert.ok(
      piece.startsWith("⟦") && piece.endsWith("⟧"),
      `"${piece}" is not in the test locale.`,
    );
  }
});

Then(
  "the answer says how long to wait before asking again",
  function (this: WebWorld) {
    assert.match(answeredOf(this).headers.get("retry-after") ?? "", /^\d+$/);
  },
);

// Where the database is, which the site is told as it starts, is never told to
// whoever asks. The database is named for what it is: the run's own.
Then(
  "the answer does not name the database's address",
  function (this: WebWorld) {
    const body = answeredOf(this).body;
    assert.ok(!body.includes("zzz_delete_me_spec_"), body);
    assert.ok(!/postgres(ql)?:\/\//.test(body), body);
    assert.ok(!/\b5432\b/.test(body), body);
  },
);

Then("the account menu does not offer the ways in", function (this: WebWorld) {
  assert.doesNotMatch(answeredOf(this).body, /href="\/account\/sign-in"/);
  assert.doesNotMatch(answeredOf(this).body, /href="\/account\/register"/);
});

Then("the tournaments are answered", function (this: WebWorld) {
  assert.equal(answeredOf(this).status, 200, answeredOf(this).body);
});

// What the site says it did ---------------------------------------------------------

Then("the log says {string}", async function (this: WebWorld, code: string) {
  await settled();
  assert.ok(
    loggedSince(sceneOf(this).logFrom).some((line) => line.includes(code)),
    `The log does not say ${code}.`,
  );
});

Then("nothing is queued to be sent", async function () {
  assert.deepEqual(await emailsFor("administrator@example.com"), []);
});

// The administrator ---------------------------------------------------------------

// The administrator is told without the reader waiting for it, so what is read of
// what was sent, or logged, waits a moment for it.
const settled = (): Promise<void> =>
  new Promise((resolve) => setTimeout(resolve, 500));

// Where the site writes its emails: a folder made for the scenario, which the
// site is told as a deployment is told where its email goes. A scenario in which
// they cannot be sent puts a file where the folder is.
const folderOf = async (world: WebWorld): Promise<string> => {
  const scene = sceneOf(world);
  if (scene.folder === undefined) {
    const parent = await mkdtemp(join(tmpdir(), "croquet-emails-"));
    made.push(parent);
    scene.folder = join(parent, "sent");
    await mkdir(scene.folder);
  }
  return scene.folder;
};

const made: string[] = [];

AfterAll(async () => {
  for (const folder of made) await rm(folder, { recursive: true, force: true });
});

Given(
  "the site's administrator's email address is {string}",
  async function (this: WebWorld, address: string) {
    const folder = await folderOf(this);
    this.baseUrl = (
      await siteTold({
        ADMINISTRATOR_EMAIL_ADDRESS: address,
        TEST_EMAIL_FOLDER: folder,
      })
    ).baseUrl;
  },
);

Given("emails cannot be sent", async function (this: WebWorld) {
  const folder = await folderOf(this);
  await rm(folder, { recursive: true, force: true });
  await writeFile(folder, "not a folder");
});

// After what is being sent has failed: a send still under way would otherwise
// find the folder mended, and the try the scenario is about would not have
// failed at all.
Given("emails can be sent again", async function (this: WebWorld) {
  await settled();
  const folder = await folderOf(this);
  await rm(folder, { recursive: true, force: true });
  await mkdir(folder);
});

// A site that is stopped while it is still writing the email it was told to
// send never finishes it, so the scenario would count one email fewer than the
// site meant to send. The restart waits for what has been sent so far to be on
// disk first. It is used after an email has been sent, so there is always one
// to wait for.
Given("the site is restarted", async function (this: WebWorld) {
  await untilSentTo(this, "administrator@example.com", 1);
  await settled();
  this.baseUrl = (await siteTold({})).baseUrl;
});

Given(
  "the database unreachable email interval is blank",
  async function (this: WebWorld) {
    this.baseUrl = (
      await siteTold({ DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES: "" })
    ).baseUrl;
  },
);

Given(
  "the database unreachable email interval is {int} minutes",
  async function (this: WebWorld, minutes: number) {
    this.baseUrl = (
      await siteTold({
        DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES: String(minutes),
      })
    ).baseUrl;
  },
);

// What was sent, as the site wrote it: a file to each email, naming who it is to
// and what it is about.
interface Sent {
  readonly to: string;
  readonly subject: string;
  readonly body: string;
}

const sentTo = async (
  world: WebWorld,
  address: string,
): Promise<readonly Sent[]> => {
  await settled();
  const folder = await folderOf(world);
  let names: string[];
  try {
    names = await readdir(folder);
  } catch {
    return [];
  }
  const sent: Sent[] = [];
  for (const name of names.sort()) {
    const file = await readFile(join(folder, name), "utf8");
    const to = /<dd id="to">([^<]*)<\/dd>/.exec(file)?.[1];
    const subject = /<dd id="subject">([^<]*)<\/dd>/.exec(file)?.[1] ?? "";
    if (to === address) sent.push({ to, subject, body: file });
  }
  return sent;
};

// A count of what was sent cannot be read after a fixed wait: the site sends in
// the background, and on a busy machine the second email can be later than that
// wait. So where emails are expected, wait for them to arrive, up to a limit,
// and only then read the count that is asserted. The fixed wait that follows
// is still what catches an email that should not have been sent, since there
// is nothing to wait for in that case.
const untilSentTo = async (
  world: WebWorld,
  address: string,
  count: number,
): Promise<void> => {
  const until = Date.now() + 10_000;
  while ((await sentTo(world, address)).length < count && Date.now() < until) {
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
};

Then(
  "an email is sent to {string}",
  async function (this: WebWorld, address: string) {
    assert.ok(
      (await sentTo(this, address)).length > 0,
      `${address} was sent nothing.`,
    );
  },
);

Then(
  "{int} email is sent to {string}",
  async function (this: WebWorld, count: number, address: string) {
    await untilSentTo(this, address, count);
    assert.equal((await sentTo(this, address)).length, count);
  },
);

Then(
  "{int} emails are sent to {string}",
  async function (this: WebWorld, count: number, address: string) {
    await untilSentTo(this, address, count);
    assert.equal((await sentTo(this, address)).length, count);
  },
);

Then("no email is sent", async function (this: WebWorld) {
  assert.deepEqual(await sentTo(this, "administrator@example.com"), []);
});

Then(
  "the email sent to {string} says the database cannot be reached",
  async function (this: WebWorld, address: string) {
    const email = (await sentTo(this, address))[0];
    assert.ok(email !== undefined, `${address} was sent nothing.`);
    assert.match(email.subject, /database/i);
  },
);

// The moment is named to the minute, since the site's clock goes on running from
// the moment it was set and what is said is not to the millisecond.
Then(
  "the email sent to {string} names the moment {string}",
  async function (this: WebWorld, address: string, moment: string) {
    const email = (await sentTo(this, address))[0];
    assert.ok(email !== undefined, `${address} was sent nothing.`);
    assert.ok(
      email.body.includes(new Date(moment).toISOString().slice(0, 16)),
      "The email does not name the moment.",
    );
  },
);
