import js from "@eslint/js";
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

export default tseslint.config(
  {
    ignores: [
      "dist",
      "reports",
      "node_modules",
      "assets",
      // Cargo's build output, which takes in the JavaScript of the Rust
      // site's generated documentation whenever `cargo doc` has been run, and
      // where it was built when the workspace was rust/, which a checkout from
      // before the move still has (.gitignore says more).
      "src/target",
      "rust",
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
