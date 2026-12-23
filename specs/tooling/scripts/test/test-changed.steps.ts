import { After, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { execFileSync, spawnSync } from "node:child_process";
import {
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import type { SpecWorld } from "../../support/world.js";

// The script is run over a repository of the scenario's own, made with git and
// holding a copy of the script, and of what it imports, because it finds the repository it is in from
// where it is and asks git what the branch changed: run over this one it would
// be answering about whatever this checkout had changed that day. Its state is
// kept here and not in the shared world, since no other feature has a use for
// it.
interface Run {
  readonly folder: string;
  answer?: { status: number | null; said: string };
}

const runs = new WeakMap<SpecWorld, Run>();

const run = (world: SpecWorld): Run => {
  const made = runs.get(world);
  assert.ok(made !== undefined, "There is no repository yet.");
  return made;
};

const git = (folder: string, ...args: string[]): void => {
  execFileSync(
    "git",
    ["-c", "user.name=Spec", "-c", "user.email=spec@example.com", ...args],
    {
      cwd: folder,
      stdio: "ignore",
    },
  );
};

Given("a repository with a main branch", function (this: SpecWorld) {
  const folder = mkdtempSync(join(tmpdir(), "test-changed-"));
  mkdirSync(join(folder, "scripts", "test"), { recursive: true });
  for (const script of ["test-changed.mjs", "tooling-specs.mjs"]) {
    copyFileSync(
      join(process.cwd(), "scripts", "test", script),
      join(folder, "scripts", "test", script),
    );
  }
  git(folder, "init", "--quiet", "--initial-branch", "main");
  git(folder, "commit", "--quiet", "--allow-empty", "--message", "The start");
  git(folder, "switch", "--quiet", "--create", "work");
  runs.set(this, { folder });
});

const addFile = (world: SpecWorld, path: string, text: string): void => {
  const file = join(run(world).folder, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, text);
};

Given(
  "the branch has a feature file {string}",
  function (this: SpecWorld, path: string) {
    addFile(this, path, "Feature: A feature\n");
  },
);

Given(
  "the branch has a source file {string}",
  function (this: SpecWorld, path: string) {
    addFile(this, path, "export {};\n");
  },
);

const ask = (world: SpecWorld, ...named: string[]): void => {
  const made = run(world);
  const result = spawnSync(
    process.execPath,
    [join(made.folder, "scripts", "test", "test-changed.mjs"), ...named],
    { cwd: made.folder, encoding: "utf8" },
  );
  made.answer = {
    status: result.status,
    said: `${result.stdout}${result.stderr}`,
  };
};

When("the changed scenarios are asked for", function (this: SpecWorld) {
  ask(this);
});

When(
  "the changed scenarios are asked for by naming {string}",
  function (this: SpecWorld, path: string) {
    ask(this, path);
  },
);

const answer = (world: SpecWorld): { status: number | null; said: string } => {
  const { answer: given } = run(world);
  assert.ok(given !== undefined, "The changed scenarios were not asked for.");
  return given;
};

Then("test:changed fails", function (this: SpecWorld) {
  assert.equal(answer(this).status, 1, answer(this).said);
});

Then("test:changed says {string}", function (this: SpecWorld, text: string) {
  assert.ok(answer(this).said.includes(text), answer(this).said);
});

Then(
  "test:changed does not say {string}",
  function (this: SpecWorld, text: string) {
    assert.ok(!answer(this).said.includes(text), answer(this).said);
  },
);

After(function (this: SpecWorld) {
  const made = runs.get(this);
  if (made !== undefined) {
    rmSync(made.folder, { recursive: true, force: true });
    runs.delete(this);
  }
});
