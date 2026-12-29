import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { Script } from "node:vm";
const read = (file) => readFileSync(file, "utf8");
const model = read("model.js").replace(/^export /gm, "");
const app = read("app.js").replace(
  /import\s+[^;]+?\s+from\s+['"]\.\/(model\.js|example\.json)['"];?/g,
  "",
);
const sample = JSON.stringify(JSON.parse(read("example.json"))).replaceAll("<", "\\u003c");
const code = `"use strict";\nconst sample=${sample};\n${model}\n{\n${app}\n}`;
new Script(code);
const html = read("index.html")
  .replace(/<link rel="stylesheet"[^>]+>/, () => "<style>" + read("style.css") + "</style>")
  .replace(/<script type="module"[^>]+><\/script>/, () => `<script type="module">${code}</script>`);
if (!html.includes("const sample=") || !html.includes("<style>") || html.includes('src="./app.js"'))
  throw Error("Check offline bundle inputs");
mkdirSync(".local", { recursive: true });
writeFileSync(".local/index.html", html);
