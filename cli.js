import { readFileSync, writeFileSync } from "node:fs";
import { rows, validate, agentBrief, importAudit } from "./model.js";

const [command, input = "example.json", batch, output] = process.argv.slice(2);
const read = (file) => JSON.parse(readFileSync(file, "utf8").replace(/^\uFEFF/, ""));
const audit = validate(read(input));
const all = rows(audit);
switch (command) {
  case "report":
    console.table(
      audit.products.map((p, i) => {
        const entries = all.filter((r) => r.g.product === i);
        const count = (s) => entries.filter((r) => r.state === s).length;
        return {
          product: p.name,
          queries: entries.length,
          site: count("Site"),
          listingOnly: count("Listing"),
          missing: count("Missing"),
          prelaunch: count("Prelaunch"),
          untested: count("Untested"),
          results: entries.reduce((n, r) => n + (r.run?.urls.length || 0), 0),
        };
      }),
    );
    break;
  case "brief":
    console.log(agentBrief(audit));
    break;
  case "append":
    if (!batch || !output) throw new Error("Provide input, batch and a new output file");
    writeFileSync(output, JSON.stringify(importAudit(audit, read(batch)), null, 2) + "\n", {
      flag: "wx",
    });
    break;
  default:
    throw new Error("Use report, brief or append");
}
