import { After, Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

import type { SpecWorld } from "../../support/world.js";

const script = resolve("scripts/claude/claude-stop-check.mjs");

// The project's own typecheck and lint stand in for the real ones: each says
// it was run, in ran.txt, and fails where the scenario has written what it is
// to say on failing. Neither file is code, so neither is what the check looks
// at.
const standIn = `const fs = require("node:fs");
const name = process.argv[2];
fs.appendFileSync("ran.txt", name + "\\n");
const failing = "fails-" + name + ".txt";
if (fs.existsSync(failing)) {
  console.log(fs.readFileSync(failing, "utf8"));
  process.exit(1);
}
`;

const packageJson = JSON.stringify({
  name: "stop-check-project",
  private: true,
  scripts: {
    typecheck: "node checks.cjs typecheck",
    lint: "node checks.cjs lint",
  },
});

const project = (world: SpecWorld): string => {
  assert.ok(world.stopCheckProject !== undefined, "There is no project.");
  return world.stopCheckProject;
};

// A folder of its own, and git kept from looking above it, so that a folder
// that is not a repository is not taken for part of one that holds it.
const environment = (folder: string): NodeJS.ProcessEnv => ({
  ...process.env,
  CLAUDE_PROJECT_DIR: folder,
  GIT_CEILING_DIRECTORIES: dirname(folder),
});

const git = (folder: string, ...args: string[]): void => {
  const run = spawnSync(
    "git",
    [
      "-c",
      "user.name=Stop Check",
      "-c",
      "user.email=stop-check@example.invalid",
      "-c",
      "commit.gpgsign=false",
      ...args,
    ],
    { cwd: folder, encoding: "utf8", env: environment(folder) },
  );
  assert.equal(run.status, 0, `${run.stdout}${run.stderr}`);
};

const made = (world: SpecWorld): string => {
  const folder = mkdtempSync(join(tmpdir(), "stop-check-"));
  world.stopCheckProject = folder;
  writeFileSync(join(folder, "package.json"), packageJson);
  writeFileSync(join(folder, "checks.cjs"), standIn);
  writeFileSync(join(folder, "code.ts"), "export const kept = 1;\n");
  writeFileSync(join(folder, "notes.md"), "Notes.\n");
  return folder;
};

const asked = (world: SpecWorld): { status: number | null; said: string } => {
  const folder = project(world);
  const run = spawnSync(process.execPath, [script], {
    cwd: folder,
    input: world.stopCheckInput ?? JSON.stringify({ stop_hook_active: false }),
    encoding: "utf8",
    env: environment(folder),
  });
  return { status: run.status, said: run.stderr };
};

// What has been run since the scenario last cleared it.
const ran = (world: SpecWorld): string[] => {
  const file = join(project(world), "ran.txt");
  return existsSync(file)
    ? readFileSync(file, "utf8")
        .split("\n")
        .filter((line) => line !== "")
    : [];
};

const forgetWhatRan = (world: SpecWorld): void => {
  rmSync(join(project(world), "ran.txt"), { force: true });
};

After(function (this: SpecWorld) {
  if (this.stopCheckProject !== undefined) {
    rmSync(this.stopCheckProject, { recursive: true, force: true });
  }
});

Given("a project as it was committed", function (this: SpecWorld) {
  const folder = made(this);
  git(folder, "init", "-q");
  git(folder, "add", "-A");
  git(folder, "commit", "-q", "-m", "As it was");
});

Given("a project that is not a git repository", function (this: SpecWorld) {
  made(this);
});

Given("a file of code has changed", function (this: SpecWorld) {
  writeFileSync(join(project(this), "code.ts"), "export const kept = 2;\n");
});

Given("the file of code has changed again", function (this: SpecWorld) {
  writeFileSync(join(project(this), "code.ts"), "export const kept = 3;\n");
});

Given("a new file of code has been written", function (this: SpecWorld) {
  writeFileSync(join(project(this), "new.mjs"), "export const made = 1;\n");
});

Given("a file that is not code has changed", function (this: SpecWorld) {
  writeFileSync(join(project(this), "notes.md"), "Other notes.\n");
});

Given(
  "the typecheck fails saying {string}",
  function (this: SpecWorld, said: string) {
    writeFileSync(join(project(this), "fails-typecheck.txt"), said);
  },
);

Given(
  "the lint fails saying {string}",
  function (this: SpecWorld, said: string) {
    writeFileSync(join(project(this), "fails-lint.txt"), said);
  },
);

Given("the stop check has passed it", function (this: SpecWorld) {
  assert.equal(asked(this).status, 0);
  forgetWhatRan(this);
});

Given("the stop check has been asked", function (this: SpecWorld) {
  asked(this);
  forgetWhatRan(this);
});

Given(
  "Claude Code has already been sent back by the stop check",
  function (this: SpecWorld) {
    this.stopCheckInput = JSON.stringify({ stop_hook_active: true });
  },
);

Given(
  "the stop check is sent {string}",
  function (this: SpecWorld, raw: string) {
    this.stopCheckInput = raw;
  },
);

When("the stop check is asked", function (this: SpecWorld) {
  this.stopCheckAnswer = asked(this);
});

const answer = (world: SpecWorld): { status: number | null; said: string } => {
  assert.ok(world.stopCheckAnswer !== undefined, "The check was not asked.");
  return world.stopCheckAnswer;
};

// Exit status 2 is how a hook refuses; any other status lets Claude Code stop.
Then("Claude Code may finish", function (this: SpecWorld) {
  assert.equal(answer(this).status, 0, answer(this).said);
});

Then("Claude Code is sent back", function (this: SpecWorld) {
  assert.equal(answer(this).status, 2, answer(this).said);
});

Then("the stop check says {string}", function (this: SpecWorld, words: string) {
  assert.ok(answer(this).said.includes(words), answer(this).said);
});

Then("the typecheck was run", function (this: SpecWorld) {
  assert.ok(ran(this).includes("typecheck"), ran(this).join(", "));
});

Then("the typecheck was not run", function (this: SpecWorld) {
  assert.ok(!ran(this).includes("typecheck"), ran(this).join(", "));
});

Then("the lint was run", function (this: SpecWorld) {
  assert.ok(ran(this).includes("lint"), ran(this).join(", "));
});

Then("the lint was not run", function (this: SpecWorld) {
  assert.ok(!ran(this).includes("lint"), ran(this).join(", "));
});
