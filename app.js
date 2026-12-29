import sample from "./example.json";
import {
  validate,
  states,
  stages,
  rows,
  classify,
  result,
  addRuns,
  importAudit,
  agentBrief,
} from "./model.js";

const el = (id) => document.getElementById(id);
const key = "open-search-crm-v1";
const esc = (s) =>
  String(s ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
const link = (url, title) =>
  `<a href="${esc(url)}" target="_blank" rel="noopener noreferrer">${esc(title)} ↗</a>`;
const badge = (s, type = 0) => `<span class="badge b${type}">${esc(s)}</span>`;
const glyphs = [
  '<path d="M8 16c-5 0-5 5-5 5s5 0 5-5ZM8 13l-4-1 4-4h3m0 8 1 4 4-4v-3M7 12l5 5C17 13 21 9 21 3c-6 0-10 4-14 9Z"/><circle cx="15" cy="9" r="1.4"/>',
  '<rect x="3" y="7" width="18" height="14" rx="3"/><path d="M9 7V4h6v3M3 12q9 5 18 0M12 13v3"/>',
  '<path d="m12 2 9 5v10l-9 5-9-5V7ZM3 7l9 5 9-5M12 12v10M8 5l9 5"/>',
  '<path d="M4 13a8 8 0 1 1 16 0q0 3-4 4v4H8v-4q-4-1-4-4ZM11 21v-3m2 3v-3"/><circle cx="9" cy="12" r="1.3"/><circle cx="15" cy="12" r="1.3"/>',
];
const icon = (i) =>
  `<span class="icon c${i % 4}"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round">${glyphs[i % 4]}</svg></span>`;
const dlg = el("drawer");
let data = validate(sample),
  mode = "audit",
  product = -1,
  filter = "All";
try {
  const saved = localStorage.getItem(key);
  if (saved) data = validate(JSON.parse(saved));
} catch {
  el("save").textContent = "Storage unavailable. Please use Export.";
}
function commit(next) {
  data = validate(next);
  try {
    localStorage.setItem(key, JSON.stringify(data));
    el("save").textContent = "Saved locally.";
  } catch {
    alert("Storage unavailable or full. Please export a backup now.");
  }
  render();
}
function render() {
  const all = rows(data),
    audit = mode === "audit";
  const dates = all
    .map((r) => r.run?.date)
    .filter(Boolean)
    .sort();
  el("project").textContent =
    data.name + "  /  " + (dates.length ? "Last checked " + dates.at(-1) : "Awaiting checks");
  el("heading").textContent = audit ? "Search visibility" : "Action plan";
  for (const name of ["audit", "plan"]) el(name).classList.toggle("selected", mode === name);
  el("find").placeholder = audit ? "Search queries" : "Search tasks or owners";
  el("cards").innerHTML = data.products
    .map((p, i) => {
      const entries = all.filter((r) => r.g.product === i),
        hits = entries.filter((r) => r.hit).length,
        checked = entries.filter((r) => r.run).length;
      return `<button class="card" data-p="${i}" aria-pressed="${product === i}"><strong>${icon(i)}${esc(p.name)}</strong>
    <div class="metric"><b>${hits}</b> / ${checked} <span>${p.prelaunch ? "Prelaunch" : checked ? Math.round((100 * hits) / checked) + "% visible" : "Untested"}</span></div>
    <div class="bar">${entries.map((r) => `<i class="d${states.indexOf(r.state)}" title="${esc(r.item.q)} · ${r.state}"></i>`).join("")}</div></button>`;
    })
    .join("");
  el("legend").innerHTML =
    `<span>${all.length} queries</span>` +
    states
      .map((s, i) =>
        all.some((r) => r.state === s)
          ? `<span><i class="d${i}"></i>${s} ${all.filter((r) => r.state === s).length}</span>`
          : "",
      )
      .join("") +
    (product >= 0 ? '<button id="clear">Clear product ×</button>' : "");
  el("cards")
    .querySelectorAll("button")
    .forEach(
      (b) =>
        (b.onclick = () => {
          product = product === +b.dataset.p ? -1 : +b.dataset.p;
          filter = "All";
          render();
        }),
    );
  if (el("clear"))
    el("clear").onclick = () => {
      product = -1;
      render();
    };
  table();
}
function table() {
  const audit = mode === "audit",
    q = el("find").value.trim().toLowerCase();
  const records = (
    audit
      ? rows(data)
      : data.groups
          .map((g, index) => ({
            g,
            index,
            p: data.products[g.product],
            state: g.stage || stages[0],
          }))
          .sort((a, b) => a.g.priority - b.g.priority)
  ).filter(
    ({ g, p, item }) =>
      (product === -1 || g.product === product) &&
      [
        p.name,
        g.topic,
        ...(audit ? [item.q] : [g.task, g.action, g.owner, g.contact, g.notes, g.due]),
      ]
        .join(" ")
        .toLowerCase()
        .includes(q),
  );
  const opts = ["All", ...(audit ? states : stages)];
  el("filters").innerHTML = opts
    .map((s) => {
      const n = records.filter((r) => s === "All" || r.state === s).length;
      return n || filter === s || s === "All"
        ? `<button class="${s === filter ? "on" : ""}" data-state="${s}">${s} <small>${n}</small></button>`
        : "";
    })
    .join("");
  el("filters")
    .querySelectorAll("button")
    .forEach(
      (b) =>
        (b.onclick = () => {
          filter = b.dataset.state;
          table();
        }),
    );
  const filtered = records.filter((r) => filter === "All" || r.state === filter);
  const heads = audit
    ? ["Search query", "Product", "Visibility", "Results", "Topic"]
    : ["Next action", "Product", "Stage", "Owner", "Follow-up"];
  el("table").innerHTML = filtered.length
    ? `<table><thead><tr>${heads.map((h) => "<th>" + h + "</th>").join("")}<th></th></tr></thead><tbody>${filtered
        .map(
          ({ g, p, index, item, state, run }) => `<tr data-row="${audit ? item.id : index}">
    <td><button class="row">${audit ? "" : '<span class="priority">P' + g.priority + "</span>"}${esc(audit ? item.q : g.task)}</button></td>
    <td><span class="product">${icon(g.product)}${esc(p.name)}</span></td>
    <td>${badge(state, audit ? states.indexOf(state) : [3, 1, 0, 0][stages.indexOf(state)])}</td>
    <td>${audit ? (run?.urls.length ?? "—") : esc(g.owner || "Unassigned")}</td><td>${esc(audit ? g.topic : g.due || "—")}</td><td>›</td></tr>`,
        )
        .join("")}</tbody></table>`
    : '<p class="empty">No matches. Try clearing a filter.</p>';
  el("table")
    .querySelectorAll("tr[data-row]")
    .forEach(
      (tr) => (tr.onclick = () => (audit ? evidence(+tr.dataset.row) : task(+tr.dataset.row))),
    );
}
function show(kicker, title, html) {
  dlg.innerHTML = `<button id="close" aria-label="Close">×</button><div class="eyebrow">${esc(kicker)}</div><h2>${esc(title)}</h2>${html}`;
  if (!dlg.open) dlg.showModal();
  el("close").onclick = () => dlg.close();
  dlg.scrollTop = 0;
}
function evidence(id) {
  const { p, item, g, index, state } = rows(data).find((r) => r.item.id === id);
  show(
    p.name + " / Query " + id,
    item.q,
    `${badge(state, states.indexOf(state))} &nbsp; ${link("https://www.google.com/search?q=" + encodeURIComponent(item.q), "Search Google")}
    <div class="callout"><div class="eyebrow">P${g.priority} · ${esc(g.topic)}</div><h3>${esc(g.task)}</h3><p>${esc(g.action)}</p><button id="action">Open task →</button></div>
    <details><summary>Record another search</summary><form id="recheck">
    <label>Search source<input required name="source" placeholder="Provider and market"></label>
    <label>Date<input type="date" name="date" required value="${new Date().toISOString().slice(0, 10)}"></label>
    <label>Result URLs, one per line<textarea name="urls" required rows="5"></textarea></label>
    <button class="primary">Save results</button></form></details>
    <h3>Search history</h3>
    ${
      item.runs
        .slice()
        .reverse()
        .map(
          (run) =>
            `<h4>${esc(run.source)} · ${run.date} · ${result(p, run)}</h4><ol>${run.urls
              .map((url) => {
                const match = classify(p, url);
                return `<li>${match ? badge(match, states.indexOf(match)) + " " : ""}${link(url, url.replace(/^https?:\/\//, ""))}</li>`;
              })
              .join("")}</ol>`,
        )
        .join("") || "<p>No results recorded yet.</p>"
    }`,
  );
  el("action").onclick = () => task(index);
  el("recheck").onsubmit = (e) => {
    e.preventDefault();
    const { source, date, urls } = Object.fromEntries(new FormData(e.target));
    try {
      commit(addRuns(data, [{ id, q: item.q, source, date, urls: urls.trim().split(/\s+/) }]));
      evidence(id);
    } catch (err) {
      alert(err.message);
    }
  };
}
function task(i) {
  const g = data.groups[i];
  show(
    data.products[g.product].name + " / " + g.topic,
    g.task,
    `<p>${esc(g.action)}</p>
    ${g.page ? link(g.page, "View target page") : "No target page confirmed"}
    <form id="edit"><div class="pair"><label>Stage<select name="stage">${stages.map((s) => `<option ${g.stage === s ? "selected" : ""}>${s}</option>`).join("")}</select></label>
    <label>Priority<select name="priority">${[1, 2, 3].map((n) => `<option value="${n}" ${g.priority === n ? "selected" : ""}>P${n}</option>`).join("")}</select></label></div>
    <div class="pair"><label>Owner<input name="owner" value="${esc(g.owner)}"></label><label>Follow-up<input name="due" type="date" value="${esc(g.due)}"></label></div>
    <label>Contact or publication<input name="contact" value="${esc(g.contact)}"></label>
    <label>Target URL<input name="page" type="url" value="${esc(g.page)}"></label>
    <label>Notes<textarea rows="3" name="notes">${esc(g.notes)}</textarea></label>
    <button class="primary">Save changes</button></form>
    <h3>Related queries</h3>${g.queries.map((item) => `<button class="related" data-id="${item.id}">${esc(item.q)} ↗</button>`).join("")}`,
  );
  dlg.querySelectorAll(".related").forEach((b) => (b.onclick = () => evidence(+b.dataset.id)));
  el("edit").onsubmit = (e) => {
    e.preventDefault();
    const next = structuredClone(data),
      values = Object.fromEntries(new FormData(e.target));
    Object.assign(next.groups[i], values, { priority: Number(values.priority) });
    try {
      commit(next);
      dlg.close();
    } catch (err) {
      alert(err.message);
    }
  };
}
function download(name, body) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([body], { type: "text/plain;charset=utf-8" }));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 10000);
}
el("brief").onclick = () => download("search-agent.md", agentBrief(data));
el("export").onclick = () => download("search-audit.json", JSON.stringify(data, null, 2));
el("import").onclick = () => el("file").click();
el("file").onchange = async (e) => {
  const file = e.target.files[0];
  if (!file) return;
  e.target.value = "";
  try {
    const input = JSON.parse(await file.text());
    const next = importAudit(data, input);
    if (
      !Array.isArray(input) &&
      input.kind !== "discovery" &&
      !confirm("Replace this browser’s audit, including notes? Export a backup first if needed.")
    )
      return;
    product = -1;
    filter = "All";
    el("find").value = "";
    commit(next);
  } catch (err) {
    alert("Import failed. " + err.message);
  }
};
el("find").oninput = table;
for (const m of ["audit", "plan"])
  el(m).onclick = () => {
    mode = m;
    filter = "All";
    el("find").value = "";
    render();
  };
el("method").onclick = () =>
  show(
    "Method",
    "Reading the audit",
    `<p>Select a product to filter the table. Each segment stands for one query. The count shows matches out of checked queries. The legend always totals the whole portfolio.</p>
<p><b>Site</b> means a configured product page appeared in the latest sample. <b>Listing</b> means only a configured external listing appeared. <b>Missing</b> means neither appeared. <b>Prelaunch</b> has no registered destination. <b>Untested</b> has no results yet.</p>
<p>The sample uses individual English searches in ChatGPT web search. Returned links can be noisy, repeated or unrelated. Their order does not measure Google rank. The prompts are research hypotheses with no volume estimates.</p>
<h3>Working with an agent</h3><p>Download Agent brief, give it to a web-enabled agent and import the returned JSON to add a topic or recheck existing searches. Export a full JSON backup to edit products, matching rules or topics. Importing a full backup replaces local data.</p>
<h3>Follow-up</h3><p>Open any query to inspect links or record another check. Each topic shares one CRM task. P1 is the highest editorial priority. Recheck after publication before marking it verified.</p>`,
  );
render();
