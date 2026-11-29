// What a manager asks of the website's own interface for a tournament's
// notes, and what they change in them (managerNotes.feature).
import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../../support/world.js";
import { answered, told } from "../../v1/apiOfApps.js";
import { within } from "../advantage/apiScene.js";
import { bare } from "../../v1/permissions/permissions.steps.js";
import { askedAsCaller, listOf } from "../asCaller.js";

const partOf = (id: string): string => id.slice(id.indexOf("/") + 1);

// An id of the right kind that nothing was ever made with.
const nobody = "00000000-0000-4000-8000-000000000001";

const notesAt = (world: WebWorld, tournament: string): string =>
  `/api/site/tournaments/${bare(world, tournament)}/notes`;

const notePart = (
  world: WebWorld,
  tournament: string,
  title: string,
): string => {
  const id = world.notes.get(within(tournament, title));
  assert.ok(id !== undefined, `No note called ${title} in ${tournament}.`);
  return partOf(id);
};

// ---- The list

interface NoteListed {
  title: string;
  slug: string;
  description?: unknown;
}

const notesOf = (world: WebWorld): readonly NoteListed[] =>
  listOf(world, "notes") as readonly NoteListed[];

const noteListed = (world: WebWorld, title: string): NoteListed => {
  const found = notesOf(world).find((each) => each.title === title);
  assert.ok(found !== undefined, `"${title}" is not listed.`);
  return found;
};

When(
  "the notes of {string} are asked for",
  async function (this: WebWorld, tournament: string) {
    await askedAsCaller(this, notesAt(this, tournament));
  },
);

When(
  "the notes of a tournament that is not there are asked for",
  async function (this: WebWorld) {
    await askedAsCaller(this, `/api/site/tournaments/${nobody}/notes`);
  },
);

Then(
  "the notes listed hold {string}",
  function (this: WebWorld, title: string) {
    noteListed(this, title);
  },
);

Then(
  "the notes listed do not hold {string}",
  function (this: WebWorld, title: string) {
    assert.ok(!notesOf(this).some((each) => each.title === title));
  },
);

Then(
  "the notes listed hold {string} before {string}",
  function (this: WebWorld, first: string, second: string) {
    const titles = notesOf(this).map((each) => each.title);
    assert.ok(titles.includes(first) && titles.includes(second));
    assert.ok(titles.indexOf(first) < titles.indexOf(second));
  },
);

Then(
  "the note {string} listed is found at {string}",
  function (this: WebWorld, title: string, slug: string) {
    assert.equal(noteListed(this, title).slug, slug);
  },
);

Then(
  "the notes listed say nothing of what the notes say",
  function (this: WebWorld) {
    assert.ok(notesOf(this).every((each) => each.description === undefined));
  },
);

// ---- One note

When(
  "the note {string} of {string} is asked for",
  async function (this: WebWorld, title: string, tournament: string) {
    await askedAsCaller(
      this,
      `${notesAt(this, tournament)}/${notePart(this, tournament, title)}`,
    );
  },
);

When(
  "the note {string} of {string} is asked for in {string}",
  async function (
    this: WebWorld,
    title: string,
    owner: string,
    tournament: string,
  ) {
    await askedAsCaller(
      this,
      `${notesAt(this, tournament)}/${notePart(this, owner, title)}`,
    );
  },
);

When(
  "a note that is not there is asked for in {string}",
  async function (this: WebWorld, tournament: string) {
    await askedAsCaller(this, `${notesAt(this, tournament)}/${nobody}`);
  },
);

When(
  "a note of a tournament that is not there is asked for",
  async function (this: WebWorld) {
    await askedAsCaller(
      this,
      `/api/site/tournaments/${nobody}/notes/${nobody}`,
    );
  },
);

Then(
  "the note says its title is {string}",
  function (this: WebWorld, title: string) {
    assert.equal(answered(this).body["title"], title);
  },
);

Then("the note says it says {string}", function (this: WebWorld, said: string) {
  assert.equal(answered(this).body["description"], said);
});

Then("the note says it says nothing", function (this: WebWorld) {
  const said = answered(this).body["description"];
  assert.ok(said === undefined || said === null || said === "");
});

// ---- Editing

interface Edit {
  title: string | undefined;
  description: string | undefined;
}
const edits = new WeakMap<WebWorld, Edit>();
const editOf = (world: WebWorld): Edit => {
  let found = edits.get(world);
  if (found === undefined) {
    found = { title: undefined, description: undefined };
    edits.set(world, found);
  }
  return found;
};

Given(
  "the note is to be titled {string}",
  function (this: WebWorld, title: string) {
    editOf(this).title = title;
  },
);

Given("the note is to say {string}", function (this: WebWorld, said: string) {
  editOf(this).description = said;
});

const edit = async (
  world: WebWorld,
  tournament: string,
  part: string,
  title: string,
): Promise<void> => {
  const { title: titled, description } = editOf(world);
  await told(world, "PUT", `${notesAt(world, tournament)}/${part}`, {
    title: titled ?? title,
    description: description ?? world.noteSays,
  });
};

When(
  "the note {string} of {string} is edited",
  async function (this: WebWorld, title: string, tournament: string) {
    await edit(this, tournament, notePart(this, tournament, title), title);
  },
);

When(
  "a note that is not there is edited in {string}",
  async function (this: WebWorld, tournament: string) {
    await edit(this, tournament, nobody, "Nothing");
  },
);

// ---- Deleting

When(
  "the note {string} of {string} is deleted",
  async function (this: WebWorld, title: string, tournament: string) {
    await told(
      this,
      "DELETE",
      `${notesAt(this, tournament)}/${notePart(this, tournament, title)}`,
    );
  },
);

When(
  "a note that is not there is deleted in {string}",
  async function (this: WebWorld, tournament: string) {
    await told(this, "DELETE", `${notesAt(this, tournament)}/${nobody}`);
  },
);
