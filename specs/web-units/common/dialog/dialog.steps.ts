import { Then, When } from "@cucumber/cucumber";
import { strict as assert } from "node:assert";

import type { SpecWorld } from "../../../support/world.js";
import { unmarked } from "../../support/languages.js";

const dialog = "section.dialog";
const submit = '.dialog-buttons button[type="submit"]';

// WCAG 2.1 relative luminance and contrast ratio, from a computed colour.
const luminance = (colour: string): number => {
  const numbers = colour.match(/[\d.]+/g)?.map(Number) ?? [];
  assert.ok(numbers.length >= 3, `${colour} is not a colour this can read.`);
  const [red, green, blue] = numbers.slice(0, 3).map((value) => {
    const channel = value / 255;
    return channel <= 0.03928
      ? channel / 12.92
      : ((channel + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};

const contrast = (first: string, second: string): number => {
  const [lighter, darker] = [luminance(first), luminance(second)].sort(
    (a, b) => b - a,
  ) as [number, number];
  return (lighter + 0.05) / (darker + 0.05);
};

When("the dialog is submitted", async function (this: SpecWorld) {
  await this.browserPage.click(submit);
  await this.browserPage.waitForLoadState();
});

interface Rect {
  left: number;
  right: number;
  top: number;
  bottom: number;
  width: number;
  height: number;
}

interface FieldSeen {
  name: string;
  // The nearest thing around the input that draws a border: what a reader sees
  // as the field.
  box: Rect | null;
  // Whether the input says what is in it is wrong.
  invalid: boolean;
  message: {
    text: string;
    rect: Rect;
    weight: string;
    colour: string;
    background: string | null;
  } | null;
  describedBy: string[];
}

// How a field is found in the page, written once for every step that looks: by
// what is drawn and by the input's own label rather than by class names, and
// never a hidden input, which is not a field a reader sees or types into; so
// that steps cannot come to disagree about what the field is, and so that a
// field drawn some other way fails however tidy the markup around it looks.
const looking = `
  const rect = (element) => {
    const r = element.getBoundingClientRect();
    return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height };
  };
  // What a reader sees as the field: the nearest thing around the input that
  // draws a border.
  const boxOf = (input) => {
    let box = input;
    while (box && parseFloat(getComputedStyle(box).borderTopWidth) === 0) box = box.parentElement;
    return box;
  };
  // The label is the box around the field, so what is measured is the element
  // in it that holds its text: the one that does not hold the input.
  const labelTextOf = (input) => {
    const label = input.labels && input.labels[0];
    if (!label) return null;
    return [...label.children].find((child) => !child.contains(input)) || label;
  };
  // What is painted behind an element: its own background, or, where it has
  // none, the first thing around it that has one.
  const behind = (element) => {
    let back = element;
    while (back && ["rgba(0, 0, 0, 0)", "transparent"].includes(getComputedStyle(back).backgroundColor)) back = back.parentElement;
    return back ? getComputedStyle(back).backgroundColor : null;
  };
`;

// Everything each field in the dialog shows and announces beneath itself.
const fieldsOf = async (world: SpecWorld): Promise<FieldSeen[]> => {
  const seen = await world.browserPage.evaluate<FieldSeen[]>(`(() => {
    ${looking}
    return [...document.querySelectorAll("section.dialog input:not([type=hidden])")].map((input) => {
      const box = boxOf(input);
      const field = input.closest(".field");
      const message = field && field.querySelector(".field-message");
      const describedBy = (input.getAttribute("aria-describedby") || "")
        .split(/\\s+/)
        .filter(Boolean)
        .map((id) => document.getElementById(id))
        .filter(Boolean)
        .map((element) => element.textContent.trim());
      return {
        name: input.name,
        box: box ? rect(box) : null,
        invalid: input.getAttribute("aria-invalid") === "true",
        message: message
          ? {
              text: message.textContent.trim(),
              rect: rect(message),
              weight: getComputedStyle(message).fontWeight,
              colour: getComputedStyle(message).color,
              background: behind(message),
            }
          : null,
        describedBy,
      };
    });
  })()`);
  assert.ok(seen.length > 0, "The dialog has no fields.");
  return seen;
};

type WithMessage = FieldSeen & { message: NonNullable<FieldSeen["message"]> };

// The fields that have a message, which a form shows only where something
// needs attention. A dialog showing none has nothing for these steps to judge,
// and says so rather than passing over an empty list.
const messagesOf = async (world: SpecWorld): Promise<WithMessage[]> => {
  const shown = (await fieldsOf(world)).filter(
    (field): field is WithMessage => field.message !== null,
  );
  assert.ok(shown.length > 0, "No field in the dialog has a message.");
  return shown;
};

Then(
  "every message in the dialog sits beneath its field",
  async function (this: SpecWorld) {
    for (const field of await messagesOf(this)) {
      assert.ok(
        field.message.text !== "",
        `The ${field.name} field's message says nothing.`,
      );
      assert.ok(
        field.message.rect.height > 0,
        `The ${field.name} field's message is not shown.`,
      );
      assert.ok(field.box !== null);
      assert.ok(
        field.message.rect.top >= field.box.bottom - 0.5,
        `The ${field.name} field's message is not beneath the field.`,
      );
    }
  },
);

Then("every message in the dialog is bold", async function (this: SpecWorld) {
  for (const field of await messagesOf(this)) {
    assert.ok(
      Number(field.message.weight) >= 700,
      `The ${field.name} field's message has a weight of ${field.message.weight}.`,
    );
  }
});

Then(
  "every message in the dialog is announced with its field",
  async function (this: SpecWorld) {
    for (const field of await messagesOf(this)) {
      assert.ok(
        field.describedBy.includes(field.message.text),
        `The ${field.name} field does not announce "${field.message.text}".`,
      );
    }
  },
);

Then(
  "no field in the dialog is marked as wrong",
  async function (this: SpecWorld) {
    for (const field of await fieldsOf(this)) {
      assert.equal(
        field.invalid,
        false,
        `The ${field.name} field says what is in it is wrong before anything has been typed.`,
      );
    }
  },
);

Then("no field in the dialog has a message", async function (this: SpecWorld) {
  for (const field of await fieldsOf(this)) {
    assert.equal(
      field.message,
      null,
      `The ${field.name} field has a message: "${field.message?.text}".`,
    );
  }
});

// Red is the red channel well ahead of both others, whichever theme's red it is.
Then("every message in the dialog is red", async function (this: SpecWorld) {
  for (const field of await messagesOf(this)) {
    const [red = 0, green = 0, blue = 0] =
      field.message.colour.match(/[\d.]+/g)?.map(Number) ?? [];
    assert.ok(
      red >= 150 && red >= green * 1.5 && red >= blue * 1.5,
      `The ${field.name} field's message is ${field.message.colour}, which is not red.`,
    );
  }
});

Then(
  "every message in the dialog reads against its content at no less than {float} to 1",
  async function (this: SpecWorld, least: number) {
    for (const field of await messagesOf(this)) {
      assert.ok(
        field.message.background !== null,
        `Nothing behind the ${field.name} field's message.`,
      );
      const ratio = contrast(field.message.colour, field.message.background);
      assert.ok(
        ratio >= least,
        `The ${field.name} field's message reads at ${ratio.toFixed(2)} to 1, and wanted ${least}.`,
      );
    }
  },
);

interface LabelSeen {
  text: string;
  // What a reader sees as the field: the nearest thing around the input that
  // draws a border.
  box: Rect;
  input: Rect;
  label: Rect;
  fontSize: number;
  colour: string;
  // What is painted behind the label's words, which once it is lifted is its
  // own background rather than the dialog's.
  background: string | null;
  transitions: string[];
  animation: string;
}

// Each field's label as it is drawn. A field with no label, or with no border
// around it, is said here by name, so that it fails as a sentence about the
// field rather than as an error from inside the page.
const labelsOf = async (world: SpecWorld): Promise<LabelSeen[]> => {
  const seen = await world.browserPage.evaluate<
    { name: string; box: Rect | null; label: Omit<LabelSeen, "box"> | null }[]
  >(`(() => {
    ${looking}
    return [...document.querySelectorAll("section.dialog input:not([type=hidden])")].map((input) => {
      const box = boxOf(input);
      const text = labelTextOf(input);
      const style = text && getComputedStyle(text);
      return {
        name: input.name,
        box: box ? rect(box) : null,
        label: text
          ? {
              text: text.textContent.trim(),
              input: rect(input),
              label: rect(text),
              fontSize: parseFloat(style.fontSize),
              colour: style.color,
              background: behind(text),
              transitions: style.transitionDuration.split(",").map((value) => value.trim()),
              animation: style.animationName,
            }
          : null,
      };
    });
  })()`);
  assert.ok(seen.length > 0, "The dialog has no fields.");
  return seen.map(({ name, box, label }) => {
    assert.ok(label !== null, `The ${name} field has no label.`);
    assert.ok(box !== null, `The ${name} field draws no border.`);
    return { ...label, box };
  });
};

// "the email address field" is the field whose label reads "Email address".
// Found by its words with the test locale's marks taken off, so that a field is
// named the same way in a scenario whatever language the page is in.
const labelOf = async (world: SpecWorld, field: string): Promise<LabelSeen> => {
  const found = (await labelsOf(world)).find(
    (seen) => unmarked(seen.text).toLowerCase() === field.toLowerCase(),
  );
  assert.ok(found !== undefined, `The dialog has no ${field} field.`);
  return found;
};

// Found by the label a reader sees, spelled as the dialog spells it, as
// assistive technology finds a field.
const inputOf = async (world: SpecWorld, field: string) =>
  world.browserPage
    .locator(dialog)
    .getByLabel((await labelOf(world, field)).text, { exact: true });

// What a reader types, and what a field then holds and says ---------------

Then(
  /^the (.+) field is (not )?marked as wrong$/,
  async function (this: SpecWorld, field: string, not: string | undefined) {
    const invalid = await (
      await inputOf(this, field)
    ).getAttribute("aria-invalid");
    assert.equal(invalid === "true", !not);
  },
);

Then(
  /^the (.+) field has no message$/,
  async function (this: SpecWorld, field: string) {
    assert.equal(
      await (await inputOf(this, field)).getAttribute("aria-describedby"),
      null,
      `The ${field} field has a message.`,
    );
  },
);

Then(
  /^the (.+) field holds "([^"]*)"$/,
  async function (this: SpecWorld, field: string, value: string) {
    assert.equal(await (await inputOf(this, field)).inputValue(), value);
  },
);

Then(
  /^the (.+) field is empty$/,
  async function (this: SpecWorld, field: string) {
    assert.equal(await (await inputOf(this, field)).inputValue(), "");
  },
);

When(
  /^"([^"]*)" is typed into the (.+) field$/,
  async function (this: SpecWorld, text: string, field: string) {
    await (await inputOf(this, field)).fill(text);
  },
);

// A box to tick ------------------------------------------------------------------
