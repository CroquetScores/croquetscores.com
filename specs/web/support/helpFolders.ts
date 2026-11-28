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

/** Writes the pages and pictures, and has the scenario talk to a site that reads them. */
export const aHelpHolding = async (
  world: WebWorld,
  pages: readonly PageToWrite[],
  pictures: readonly PictureToWrite[] = [],
): Promise<void> => {
  const folder = await mkdtemp(join(tmpdir(), "croquet-help-"));
  made.push(folder);
  for (const page of pages) {
    await write(
      join(folder, page.tag, `${page.name}.json`),
      JSON.stringify({
        title: page.title,
        html: page.html,
        headings: [page.title],
        text: page.title,
      }),
    );
  }
  for (const picture of pictures) {
    await write(
      join(folder, "images", picture.tag, picture.name),
      picture.bytes,
    );
  }
  world.baseUrl = (await siteTold({ TEST_HELP_DIRECTORY: folder })).baseUrl;
};
