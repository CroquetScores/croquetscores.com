import { readFileSync, writeFileSync } from "node:fs";
import { Slug } from "../../src/domain/common/Slug.ts";
const dir = process.argv[2]!;
const code = (e: unknown) => String(e).replace(/^ValidationError: /, "").slice(0, 20);
const out: string[] = [];
for (const line of readFileSync(`${dir}/cases.hex`, "utf8").split("\n").filter(Boolean)) {
  const name = Buffer.from(line.slice(1), "hex").toString("utf8");
  let made: string, read: string;
  try { made = "ok:" + Buffer.from(Slug.fromName(name).toString()).toString("hex"); } catch (e) { made = "err:" + code(e); }
  try { Slug.from(name); read = "ok"; } catch (e) { read = "err:" + code(e); }
  out.push(`${made} ${read}`);
}
writeFileSync(`${dir}/ts.out`, out.join("\n") + "\n");
