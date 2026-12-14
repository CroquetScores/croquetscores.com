// Shared by every in-process scenario, which since the TypeScript site was
// taken out are only those of the repository's own tooling: the scripts that
// run the scenarios, and the guard Claude Code runs before an edit. The specs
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
}

setWorldConstructor(SpecWorld);
