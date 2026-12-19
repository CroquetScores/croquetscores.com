// What the specs see of scripts/npm-audit.mjs, which is not TypeScript.
export interface Ignored {
  readonly advisory: string;
  readonly reason: string;
}

export function judge(
  report: unknown,
  ignored: readonly Ignored[],
): { passes: boolean; said: string[] };
