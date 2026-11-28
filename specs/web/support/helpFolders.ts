// A folder holding some pages of the help and pictures for them, written as the
// build writes them, and a site told to read its help from it, as a site that
// has the test control may be told (`Config.feature`). For scenarios that need
// a help that has this page in one language and not in another, which the help
// as it is written cannot give them.
import { AfterAll } from "@cucumber/cucumber";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { siteTold } from "./site.js";
import type { WebWorld } from "./world.js";

/** A page of the help, in the language with `tag`. */
export interface PageToWrite {
  readonly tag: string;
  readonly name: string;
  readonly title: string;
  /** What the page says, as markup. A picture is `<img src="/help/images/name.png">`. */
  readonly html: string;
  /** When a page of what's new was released, as "2026-10-13". */
  readonly released?: string;
}

/** A picture, as the language with `tag` has made it. */
export interface PictureToWrite {
  readonly tag: string;
  readonly name: string;
  readonly bytes: Buffer;
}

// The folders made, taken away with the run.
const made: string[] = [];

AfterAll(async () => {
  for (const folder of made) await rm(folder, { recursive: true, force: true });
});

const write = async (file: string, content: string | Buffer): Promise<void> => {
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, content);
};

/** Writes `page` into `folder`, replacing the page of that name if it is there. */
export const writePage = async (
  folder: string,
  page: PageToWrite,
): Promise<void> => {
  await write(
    join(folder, page.tag, `${page.name}.json`),
    JSON.stringify({
      title: page.title,
      html: page.html,
      ...(page.released === undefined ? {} : { released: page.released }),
      headings: [page.title],
      text: page.title,
    }),
  );
};

// The folder each scenario's site reads its help from, made when it is first
// asked for, together with the site: a site is told where its help is as it is
// started, and is read afresh with every request, so that a page written
// afterwards is the page the site reads from then on.
const folders = new WeakMap<WebWorld, string>();

/** The folder the scenario's site reads its help from, made with the site. */
export const helpFolderOf = async (world: WebWorld): Promise<string> => {
  const found = folders.get(world);
  if (found !== undefined) return found;
  const folder = await mkdtemp(join(tmpdir(), "croquet-help-"));
  made.push(folder);
  folders.set(world, folder);
  world.baseUrl = (await siteTold({ TEST_HELP_DIRECTORY: folder })).baseUrl;
  return folder;
};

/** Writes the pages and pictures, and has the scenario talk to a site that reads them. */
export const aHelpHolding = async (
  world: WebWorld,
  pages: readonly PageToWrite[],
  pictures: readonly PictureToWrite[] = [],
): Promise<void> => {
  const folder = await helpFolderOf(world);
  for (const page of pages) await writePage(folder, page);
  for (const picture of pictures) {
    await write(
      join(folder, "images", picture.tag, picture.name),
      picture.bytes,
    );
  }
};
