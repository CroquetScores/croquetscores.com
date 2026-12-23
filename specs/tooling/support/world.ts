// Shared by every in-process scenario, which are only those of the
// repository's own tooling: the scripts that run the scenarios, and the hooks
// Claude Code runs before an edit and before it finishes. The specs
// of `specs/web` have a world of their own and do not load this.
import { setWorldConstructor, World } from "@cucumber/cucumber";

export class SpecWorld extends World {
  // What a scenario asks of the guard that Claude Code runs before an edit, as
  // the hook is given it, and what the guard answered: how it ended, and what
  // it said on the way. Absent until the guard is asked.
  public claudeGuardRequest: {
    tool?: string;
    filePath?: string;
    newText?: string;
    moreText?: string[];
    raw?: string;
  } = {};
  public claudeGuardAnswer: { status: number | null; said: string } | undefined;

  // The project a scenario asks the stop check about, a git repository in a
  // folder of its own; what the check is sent on standard input, where the
  // scenario says; and what it answered. Absent until the scenario makes them.
  public stopCheckProject: string | undefined;
  public stopCheckInput: string | undefined;
  public stopCheckAnswer: { status: number | null; said: string } | undefined;
}

setWorldConstructor(SpecWorld);
