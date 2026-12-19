// What the specs see of scripts/rust-program.mjs, which is not TypeScript.
export interface Spawned {
  readonly status: number | null;
  readonly signal?: NodeJS.Signals | null;
  readonly error?: Error & { code?: string };
  readonly stdout?: string;
}

export type Spawn = (
  command: string,
  args: readonly string[],
  options: object,
) => Spawned;

export function runProgram(options: {
  readonly root: string;
  readonly program: string;
  readonly given: readonly string[];
  readonly env: NodeJS.ProcessEnv;
  readonly spawn: Spawn;
  readonly say: (words: string) => void;
}): number;
