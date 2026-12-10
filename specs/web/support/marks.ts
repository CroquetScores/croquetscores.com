// Reading a page for the test locale's marks (languages.ts). Here rather than
// in language.steps.ts, whose rules first needed them, because every page
// whose words are held to the reader's language reads them the same way, the
// admin's among them, and one reader of them is one answer.
import { strict as assert } from "node:assert";

import type { WebWorld } from "./world.js";
import { closes, opens } from "./languages.js";

// A phrase still holding a place for something is a stray too, though it is
// marked at both ends like any other: what a reader sees is {siteName}, which
// is nobody's language, and the marks would otherwise say it came from a
// catalogue and leave it at that.
/** Whether `text` still holds a place for something, as {owner}. */
export const leftToFill = (text: string): boolean => /\{[A-Za-z]+\}/.test(text);

/** Whether `text` is marked at both ends, as a phrase from a catalogue is. */
export const isMarked = (text: string): boolean =>
  text.startsWith(opens) && text.endsWith(closes);

// Every piece of text a reader sees within `selector`, each of which must be
// marked at both ends: one that is not came from somewhere other than a
// catalogue. What the reader typed is in the fields rather than in the text,
// and is not looked at.
//
// Anything matching `names` is left out, because a name is not a word of
// anybody's language and so is in no catalogue to be marked: the site's own
// name, and each language in the list, which is named in its own language.
/** The text within `selector` that did not come from a catalogue. */
export const unmarkedWithin = async (
  world: WebWorld,
  selector: string,
  names: readonly string[] = [],
): Promise<string[]> => {
  const found = await world.browserPage.evaluate<string[] | null>(`(() => {
    const root = document.querySelector(${JSON.stringify(selector)});
    if (!root) return null;
    const named = [...root.querySelectorAll(${JSON.stringify(names.join(", ") || "nothing-at-all")})];
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    const texts = [];
    // The text read last, and where it was kept among the texts, if it was.
    let last = null;
    let lastAt = -1;
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (named.some((one) => one.contains(node))) continue;
      // A script is code and not words, whatever it says to the browser.
      if (node.parentNode && node.parentNode.nodeName === "SCRIPT") continue;
      const text = node.textContent.trim();
      // A phrase laid out over more than one line, its words parted by line
      // breaks rather than spaces, is still one phrase, read as it is said.
      const before = node.previousSibling;
      if (before?.nodeName === "BR" && before.previousSibling === last && lastAt >= 0) {
        texts[lastAt] += " " + text;
        last = node;
        continue;
      }
      last = node;
      lastAt = -1;
      // Text with no letter in it, such as the arrows Up and Down are drawn
      // as, is no word of any language.
      if (/\\p{L}/u.test(text)) lastAt = texts.push(text) - 1;
    }
    return texts;
  })()`);
  assert.ok(
    found !== null,
    `There is nothing on the page matching ${selector}.`,
  );
  assert.ok(found.length > 0, `There are no words in ${selector}.`);

  return found.filter((text) => leftToFill(text) || !isMarked(text));
};

// What a reader who cannot see something hears it announced as, which is an
// attribute rather than anything on the page.
/** The name `selector` is announced by, or nothing where it has none. */
export const announcedAs = async (
  world: WebWorld,
  selector: string,
): Promise<string | null> =>
  world.browserPage.evaluate<string | null>(
    `(() => {
      const found = document.querySelector(${JSON.stringify(selector)});
      return found ? found.getAttribute("aria-label") : null;
    })()`,
  );
