import { createRequire } from "node:module";
import { homedir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
const prefix =
  process.env.RICEMATH_JS_TOOLS ?? path.join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(path.join(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = path.dirname(fileURLToPath(import.meta.url));
const config = ts.readConfigFile(path.join(root, "tsconfig.json"), ts.sys.readFile).config;
const parsed = ts.parseJsonConfigFileContent(config, ts.sys, root);
const typeRoots = [path.join(prefix, "node_modules/@types")];
const program = ts.createProgram(
  [...parsed.fileNames, ...ts.sys.readDirectory(path.join(root, "tests"), [".ts"])],
  { ...parsed.options, types: ["node"], typeRoots },
);
export default tseslint.config({
  files: ["**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
