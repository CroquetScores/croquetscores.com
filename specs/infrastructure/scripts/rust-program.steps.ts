import { Given, Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { runProgram, type Spawned } from "../../../scripts/rust-program.mjs";
import type { SpecWorld } from "../../support/world.js";

// What the scenario says the computer is like, and what the script did on it.
// The script is run over a folder of the scenario's own, made when it is run
// and gone after, with what stands for cargo, git and the program answering as
// the scenario says and keeping what each was asked.
interface Run {
  deployed?: string | undefined;
  ownRelease: boolean;
  checkout?: string;
  noCargo: boolean;
  programStatus: number;
  root?: string;
  started: { command: string; args: readonly string[] }[];
  said: string[];
  status?: number;
}

const runs = new WeakMap<SpecWorld, Run>();

const run = (world: SpecWorld): Run => {
  let found = runs.get(world);
  if (found === undefined) {
    found = {
      ownRelease: false,
      noCargo: false,
      programStatus: 0,
      started: [],
      said: [],
    };
    runs.set(world, found);
  }
  return found;
};

const ran = (world: SpecWorld): Run & { root: string; status: number } => {
  const found = run(world);
  assert.ok(
    found.root !== undefined && found.status !== undefined,
    "The npm script was not run.",
  );
  return { ...found, root: found.root, status: found.status };
};

const fileOf = (program: string): string =>
  process.platform === "win32" ? `${program}.exe` : program;

Given(
  "a deploy brought the programs of commit {string}",
  function (this: SpecWorld, commit: string) {
    run(this).deployed = commit;
  },
);

Given("no deploy brought the programs", function (this: SpecWorld) {
  run(this).deployed = undefined;
});

Given(
  "a release build of the developer's own, with no commit",
  function (this: SpecWorld) {
    run(this).ownRelease = true;
  },
);

Given(
  "the checkout is at commit {string}",
  function (this: SpecWorld, commit: string) {
    run(this).checkout = commit;
  },
);

Given("cargo cannot be started", function (this: SpecWorld) {
  run(this).noCargo = true;
});

Given(
  "the program ends with status {int}",
  function (this: SpecWorld, status: number) {
    run(this).programStatus = status;
  },
);

When(
  "the npm script runs {string} with {string}",
  function (this: SpecWorld, program: string, given: string) {
    const state = run(this);
    const root = mkdtempSync(join(tmpdir(), "rust-program-"));
    state.root = root;
    try {
      const release = join(root, "src", "target", "release");
      if (state.deployed !== undefined || state.ownRelease) {
        mkdirSync(release, { recursive: true });
      }
      if (state.deployed !== undefined) {
        writeFileSync(join(release, "commit"), `${state.deployed}\n`);
      }
      state.status = runProgram({
        root,
        program,
        given: given.split(" "),
        env: {},
        spawn: (command, args): Spawned => {
          state.started.push({ command, args });
          if (command === "git") {
            return state.checkout === undefined
              ? { status: 128, stdout: "" }
              : { status: 0, stdout: `${state.checkout}\n` };
          }
          if (command === "cargo") {
            return state.noCargo
              ? {
                  status: null,
                  error: Object.assign(new Error("spawn cargo ENOENT"), {
                    code: "ENOENT",
                  }),
                }
              : { status: 0 };
          }
          return { status: state.programStatus };
        },
        say: (words) => state.said.push(words),
      });
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  },
);

// The programs started, which are all but cargo and git.
const programsStarted = (world: SpecWorld) =>
  ran(world).started.filter(
    ({ command }) => command !== "cargo" && command !== "git",
  );

const startedWith = (world: SpecWorld, path: string, given: string): void => {
  assert.deepEqual(programsStarted(world), [
    { command: path, args: given.split(" ") },
  ]);
};

Then(
  "the deploy's {string} is run with {string}",
  function (this: SpecWorld, program: string, given: string) {
    const { root } = ran(this);
    startedWith(
      this,
      join(root, "src", "target", "release", fileOf(program)),
      given,
    );
  },
);

Then(
  "the debug build of {string} is run with {string}",
  function (this: SpecWorld, program: string, given: string) {
    const { root } = ran(this);
    startedWith(
      this,
      join(root, "src", "target", "debug", fileOf(program)),
      given,
    );
  },
);

Then("cargo is not run", function (this: SpecWorld) {
  assert.ok(
    !ran(this).started.some(({ command }) => command === "cargo"),
    "cargo was run.",
  );
});

Then("cargo builds {string}", function (this: SpecWorld, program: string) {
  assert.deepEqual(
    ran(this).started.find(({ command }) => command === "cargo")?.args,
    ["build", "--locked", "--quiet", "--bin", program],
  );
});

Then("no program is run", function (this: SpecWorld) {
  assert.deepEqual(programsStarted(this), []);
});

Then(
  "the script ends with status {int}",
  function (this: SpecWorld, status: number) {
    assert.equal(ran(this).status, status);
  },
);

Then("the script fails", function (this: SpecWorld) {
  assert.notEqual(ran(this).status, 0);
});

Then("the script says {string}", function (this: SpecWorld, words: string) {
  const said = ran(this).said.join("\n");
  assert.ok(said.includes(words), `The script said:\n${said}`);
});
