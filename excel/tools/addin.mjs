import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (file) => readFileSync(join(root, file), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  return {
    type: type.includes("Graph")
      ? "number"
      : type.includes("|")
        ? "any"
        : type.replace(/\[\]/g, "").trim(),
    dimensionality: /Graph|\[\]/.test(type) ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    const blocks = source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\{]+)\{/g,
    );
    for (const [, doc, symbol, args, resultType] of blocks) {
      if (!doc.includes("@customfunction")) continue;
      const lines = doc.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      const description = lines
        .slice(
          0,
          lines.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!id || !description) fail(`${id ?? symbol}: missing description`);
      const parameters = args.trim()
        ? args.split(",").map((arg) => {
            const [name, type] = arg.split(":").map((s) => s.trim());
            const text = lines
              .find((line) => line.startsWith(`@param ${name} `))
              ?.slice(name.length + 8)
              .trim();
            if (!text) fail(`${id}: missing @param ${name} text`);
            return { name, description: text, ...shape(type) };
          })
        : [];
      functions.push({ id, name: id, description, parameters, result: shape(resultType) });
    }
  }
  functions.sort((a, b) => a.id.localeCompare(b.id, "en"));
  if (new Set(functions.map((f) => f.id)).size !== functions.length) fail("Duplicate function id");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = JSON.stringify(data, null, 2) + "\n";
  if (!check) {
    mkdirSync(join(root, "generated"), { recursive: true });
    writeFileSync(join(root, "generated/functions.json"), text);
    return;
  }
  const actual = read("generated/functions.json").split("\n");
  const expected = text.split("\n");
  let id = "metadata";
  for (let i = 0; i < Math.max(actual.length, expected.length); i++) {
    id = /"id": "([^"]+)"/.exec(expected[i] ?? "")?.[1] ?? id;
    if (actual[i] !== expected[i]) fail(`${id}: functions.json differs at line ${i + 1}`);
  }
}
// A deliberately restricted XML reader: no DTDs, entities or external resources.
function xmlElements(xml) {
  const stack = [],
    elements = [];
  let roots = 0;
  const tokens = xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml) fail("Malformed XML");
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?")) continue;
    if (!token.startsWith("<")) {
      if ((!stack.length && token.trim()) || /&(?!(?:amp|lt|gt|quot|apos);)/.test(token))
        fail("Malformed XML text");
      if (stack.length) stack.at(-1).text += token;
      continue;
    }
    if (token.startsWith("</")) {
      if (token !== `</${stack.pop()?.name}>`) fail("Malformed XML closing tag");
      continue;
    }
    const match = /^<([\w:.-]+)((?:\s+[\w:.-]+="[^"<&]*")*)\s*(\/?)>$/.exec(token);
    if (!match) fail("Malformed XML element");
    const attrs = [...match[2].matchAll(/([\w:.-]+)="([^"]*)"/g)];
    if (new Set(attrs.map((a) => a[1])).size !== attrs.length) fail("Duplicate XML attribute");
    const element = {
      name: match[1],
      attrs: Object.fromEntries(attrs.map((a) => [a[1], a[2]])),
      text: "",
    };
    if (!stack.length && ++roots > 1) fail("Multiple XML roots");
    elements.push(element);
    if (!match[3]) stack.push(element);
  }
  if (stack.length || roots !== 1) fail("Unclosed XML element");
  return elements;
}
const resources = {
  "excel/src/functions.html": "src/functions.html",
  "excel/src/register.js": "src/register.ts",
  "excel/generated/functions.json": "generated/functions.json",
};
function checkManifest() {
  const elements = xmlElements(read("manifest.xml"));
  const text = (name) => elements.find((e) => e.name === name)?.text.trim();
  if (!/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(text("Id") ?? ""))
    fail("Invalid manifest Id GUID");
  if (text("Version") !== JSON.parse(read("package.json")).version + ".0")
    fail("Invalid manifest Version");
  const strings = elements.filter((e) => e.name === "bt:String");
  const namespace = elements.find((e) => e.name === "Namespace");
  if (strings.find((e) => e.attrs.id === namespace?.attrs.resid)?.attrs.DefaultValue !== "GRAPHINV")
    fail("Invalid namespace");
  const urls = elements.flatMap((e) =>
    [e.attrs.DefaultValue, e.attrs.DefaultSettings, e.attrs.Value].filter((v) =>
      v?.startsWith("https://"),
    ),
  );
  for (const address of urls) {
    const url = new URL(address);
    const file = resources[url.pathname.slice(1)];
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      !file ||
      !existsSync(join(root, file))
    )
      fail(`Missing manifest resource: ${address}`);
  }
  for (const e of elements.filter((e) => e.attrs.resid)) {
    if (!elements.some((r) => r.attrs.id === e.attrs.resid))
      fail(`Missing manifest resource id: ${e.attrs.resid}`);
  }
  return urls;
}
function build(out) {
  if (!out) fail("build requires an output directory");
  checkManifest();
  functionsJson(true);
  const destination = resolve(out);
  execFileSync(
    "tsc",
    ["-p", join(root, "tsconfig.json"), "--rootDir", resolve(root, ".."), "--outDir", destination],
    { stdio: "inherit" },
  );
  const copy = (source, target) => {
    const to = join(destination, target);
    mkdirSync(dirname(to), { recursive: true });
    copyFileSync(source, to);
  };
  copy(join(root, "package.json"), "excel/package.json");
  for (const file of ["graph-invariants.js", "graph-invariants.d.ts", "package.json"])
    copy(join(root, "../wasm/js", file), `wasm/js/${file}`);
  for (const [target, source] of Object.entries(resources)) {
    if (!target.endsWith(".js")) copy(join(root, source), target);
    if (!existsSync(join(destination, target))) fail(`Missing built resource: ${target}`);
  }
  copy(join(root, "manifest.xml"), "manifest.xml");
  const module = join(root, "../target/wasm/ricemath_graph_invariants_wasm.wasm");
  if (existsSync(module)) copy(module, "excel/src/ricemath_graph_invariants_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(argument === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(argument);
  else fail("Expected functions-json [--check], check-manifest or build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
