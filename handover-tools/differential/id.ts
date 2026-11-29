import { readFileSync, writeFileSync } from "node:fs";
import { AccountId } from "../../src/domain/aggregates/accounts/AccountId.ts";
const dir = process.argv[2]!;
const out: string[] = [];
for (const line of readFileSync(`${dir}/cases.hex`, "utf8").split("\n").filter(Boolean)) {
  const written: string = Buffer.from(line.slice(1), "hex").toString("utf8");
  try { AccountId.from(written); out.push("accept"); } catch (failure) { out.push("refuse " + ((failure as { issues?: { code?: string }[] }).issues?.[0]?.code ?? String(failure).slice(0, 40))); }
}
writeFileSync(`${dir}/ts.out`, out.join("\n") + "\n");
