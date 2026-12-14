import js from "@eslint/js";
import { dirname, relative, resolve, sep } from "node:path";
import tseslint from "typescript-eslint";

/**
 * @param {string} message
 * @param {...string} groups
 * @returns {import("eslint").Linter.RulesRecord}
 */
const forbid = (message, ...groups) => ({
  "no-restricted-imports": [
    "error",
    { patterns: groups.map((group) => ({ group: [group], message })) },
  ],
});

// The black-box specs know the site by its address and nothing else, so what
// one of them may import is decided by where the import leads, which a pattern
// cannot say: ../support/world.js is its own support from one folder and the
// repository's from another. Packages are an allow list, and anything outside
// specs/web fails, whatever it is called.
const blackBoxPackages = new Set(["@cucumber/cucumber", "playwright", "pg"]);
const blackBox = {
  meta: {
    type: "problem",
    messages: {
      outside:
        "specs/web knows the site by its address alone (AI.md §5). {{ what }} is not in specs/web.",
      package:
        "specs/web may use only {{ allowed }} and Node's own modules, not {{ what }}.",
    },
    schema: [],
  },
  create(context) {
    const web = resolve(import.meta.dirname, "specs", "web");
    const check = (node) => {
      const what = node.source?.value;
      if (typeof what !== "string") return;
      if (what.startsWith(".")) {
        const target = resolve(dirname(context.filename), what);
        const inside = relative(web, target);
        if (inside === ".." || inside.startsWith(`..${sep}`)) {
          context.report({ node, messageId: "outside", data: { what } });
        }
        return;
      }
      if (what.startsWith("node:") || blackBoxPackages.has(what)) return;
      context.report({
        node,
        messageId: "package",
        data: { what, allowed: [...blackBoxPackages].join(", ") },
      });
    };
    return {
      ImportDeclaration: check,
      ExportAllDeclaration: check,
      ExportNamedDeclaration: check,
      ImportExpression: (node) => {
        const what = node.source;
        if (what.type !== "Literal") {
          context.report({
            node,
            messageId: "package",
            data: { what: "a computed import", allowed: "its own files" },
          });
        } else check({ ...node, source: what });
      },
    };
  },
};

export default tseslint.config(
  {
    ignores: [
      "dist",
      "reports",
      "node_modules",
      "assets",
      // Cargo's build output, which takes in the JavaScript of the Rust port's
      // generated documentation whenever `cargo doc` has been run.
      "rust/target",
      // Scratch scripts for one-off jobs, kept out of the project's tsconfig,
      // so the linter has nothing to check them against.
      "temp",
      // Runs in k6's own runtime, which has its own globals and imports.
      "scripts/*.k6.js",
    ],
  },
  js.configs.recommended,
  ...tseslint.configs.recommendedTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        // Only the TypeScript configuration at the root belongs to no project.
        // The scripts and the other configuration are plain JavaScript, and are
        // parsed without one (below), so they do not count towards its limit.
        projectService: { allowDefaultProject: ["*.ts"] },
        tsconfigRootDir: import.meta.dirname,
      },
    },
  },
  // Configuration and tooling are plain JavaScript with no project of their
  // own, so there are no types to check them against.
  {
    files: ["**/*.js", "**/*.mjs"],
    ...tseslint.configs.disableTypeChecked,
    languageOptions: {
      // Kept from the line above, which this object would otherwise replace:
      // without it these files are still parsed against the default project,
      // and each one counts towards its limit.
      ...tseslint.configs.disableTypeChecked.languageOptions,
      // Named rather than pulled from a globals package: this is the whole list
      // these files use, and a short list that is true beats a long one.
      globals: {
        AbortSignal: "readonly",
        Buffer: "readonly",
        console: "readonly",
        fetch: "readonly",
        process: "readonly",
      },
    },
  },
  // The admin SPA has its own tsconfig, which the project service finds.
  {
    files: ["src/web/admin/**/*.tsx", "src/web/admin/**/*.ts"],
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
  },
  // specs/web runs the site as a process and knows it by its address. Loading
  // anything of the repository's would make a scenario here a statement about
  // how the site is built rather than about what it does.
  {
    files: ["specs/web/**/*.ts"],
    plugins: { "black-box": { rules: { "only-the-site": blackBox } } },
    rules: { "black-box/only-the-site": "error" },
  },
  // What is left of src/domain is the tie-breaks the admin offers and the
  // validation they are written with. It still names nothing outside itself, as
  // the domain never did, so that it cannot come to lean on the admin's pages.
  {
    files: ["src/domain/**/*.ts"],
    rules: forbid(
      "domain does not know that the admin or anything else exists.",
      "**/web/**",
    ),
  },
);
