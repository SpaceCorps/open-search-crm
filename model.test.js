import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { rows, validate, agentBrief, addRuns, result, classify } from "./model.js";
const data = validate(JSON.parse(readFileSync("example.json")));
const all = rows(data);
const run = {
  id: 1,
  q: all[0].item.q,
  date: "2027-01-30",
  source: "test",
  urls: ["https://play.spacecorps.tech/"],
};
test("reproduces the 100-query baseline", () => {
  assert.equal(all.length, 100);
  assert.equal(all.flatMap((r) => r.run.urls).length, 1400);
  assert.deepEqual(
    data.products.map((p) => all.filter((r) => r.p === p && r.hit).length),
    [5, 0, 8, 0],
  );
  assert.equal(all.filter((r) => r.state === "Site").length, 10);
  assert.equal(all.filter((r) => r.state === "Prelaunch").length, 25);
});
test("matching has domain and path boundaries", () => {
  const p = data.products[2];
  assert.equal(classify(p, "https://space3d.dev.example.com"), "");
  assert.equal(classify(p, "https://github.com/SpaceCorps/Space3dOther"), "");
  assert.equal(classify(p, "https://github.com/SpaceCorps/Space3d?x=1"), "Listing");
  assert.equal(
    result(p, { urls: ["https://github.com/SpaceCorps/Space3d", "https://space3d.dev/"] }),
    "Site",
  );
  assert.equal(result(p, undefined), "Untested");
});
test("cannot import bad results, duplicates or stale runs", () => {
  for (const delta of [
    { urls: ["javascript:alert(1)"] },
    { urls: [] },
    { id: 17 },
    { date: "2027-02-31" },
    { date: "2026-01-01" },
  ]) {
    assert.throws(() => addRuns(data, [{ ...run, ...delta }]));
  }
  assert.throws(() => addRuns(data, [run, run]));
  const bad = structuredClone(data);
  bad.groups[0].queries[1].q = run.q.toUpperCase() + "?";
  assert.throws(() => validate(bad));
});
test("append keeps CRM and history, brief excludes notes", () => {
  const d = structuredClone(data);
  d.groups[0].notes = "private memo";
  const updated = addRuns(d, [run]);
  assert.equal(rows(updated)[0].state, "Site");
  assert.equal(rows(updated)[0].item.runs.length, 2);
  assert.equal(updated.groups[0].notes, "private memo");
  assert.ok(!agentBrief(updated).includes("private memo"));
  assert.equal(rows(d)[0].item.runs.length, 1);
});
import { importAudit } from "./model.js";
test("discovery adds new questions without replacing tasks", () => {
  const discovery = {
    kind: "discovery",
    product: "obop",
    topic: "New intent",
    task: "New task",
    action: "Show it",
    priority: 2,
    queries: [{ q: "Test a new prompt" }],
  };
  const next = importAudit(data, discovery);
  assert.equal(rows(next).at(-1).state, "Untested");
  assert.equal(rows(next).at(-1).item.id, 101);
  assert.throws(() => importAudit(next, discovery));
  assert.equal(data.groups.length, 20);
});
