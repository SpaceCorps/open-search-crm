//! Offline, single-file report. Only explicitly rendered public fields leave the audit.
use super::{Counts, order};
use crate::model::{Audit, Group, Product, Query, State};
use anyhow::{Result, ensure};
use std::fmt::Write;
use url::{Position, Url};

fn esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn label(state: State) -> &'static str {
    match state {
        State::Site => "Site",
        State::Listing => "Listing",
        State::Missing => "Missing",
        State::Prelaunch => "Prelaunch",
        State::Untested => "Untested",
    }
}

fn badge(state: State) -> String {
    let name = label(state);
    format!(r#"<span class="badge {name}">{name}</span>"#)
}

struct Links {
    full: bool,
}
impl Links {
    // All URL fields passed here are validated HTTP(S) URLs by Audit::validate.
    fn anchor(&self, raw: &str, title: &str) -> String {
        let url = Url::parse(raw).expect("validated URL");
        let text = if self.full {
            raw
        } else {
            &url[..Position::AfterPath]
        };
        let href = esc(text);
        let name = if title.trim().is_empty() {
            String::new()
        } else {
            format!("<strong>{}</strong>", esc(title))
        };
        format!(
            r#"<a target="_blank" rel="noopener noreferrer" href="{href}">{name}<span>{href}</span></a>"#
        )
    }
}

fn prompt(p: &Product, q: &Query) -> String {
    let state = p.state(q.runs.last());
    format!(
        r##"<a class="row prompt {state:?}" href="#search-{}"><small>#{}</small><strong>{}</strong>{}</a>"##,
        q.id,
        q.id,
        esc(&q.q),
        badge(state)
    )
}

fn history(out: &mut String, p: &Product, task: usize, q: &Query, links: &Links) {
    write!(out,r##"<section class="view" id="search-{}"><a href="#task-{task}">Task {task} · View improvement</a>
        <div class="overline">{} / Search #{}</div><h1>“{}”</h1>"##,q.id,esc(&p.name),q.id,esc(&q.q)).unwrap();
    if q.runs.is_empty() {
        out.push_str("<p>Untested. No results have been recorded for this prompt.</p>");
    }
    for (i, run) in q.runs.iter().enumerate().rev() {
        let state = p.state(Some(run));
        let current = if i + 1 == q.runs.len() {
            "Latest"
        } else {
            "Earlier"
        };
        write!(
            out,
            r#"<h2>{current} · {} {}</h2><p>{} · {} links in returned order</p>"#,
            esc(&run.date),
            badge(state),
            esc(&run.source),
            run.urls.len()
        )
        .unwrap();
        if !run.summary.is_empty() {
            write!(out, "<blockquote>{}</blockquote>", esc(&run.summary)).unwrap();
        }
        let message = match state {
            State::Prelaunch => "This observation is excluded from visibility scoring.",
            State::Missing => "No configured site or listing appeared in this sample.",
            State::Listing => "A configured listing appeared without a direct site match.",
            State::Site => "The sample includes a direct site match.",
            State::Untested => unreachable!(),
        };
        write!(
            out,
            "<p>{message} Result order does not indicate Google rank.</p><ol class='panel'>"
        )
        .unwrap();
        for (j, url) in run.urls.iter().enumerate() {
            let found = p.classify(url);
            let mark = if state.hit() && found.hit() {
                badge(found)
            } else {
                String::new()
            };
            let title = run.titles.get(j).map_or("", String::as_str);
            write!(
                out,
                "<li class='row link'><small>{}</small>{}{mark}</li>",
                j + 1,
                links.anchor(url, title)
            )
            .unwrap();
        }
        out.push_str("</ol>");
    }
    write!(out,r##"<p><a href="#task-{task}">Back to task {task}</a> · <a href="#searches">Browse searches</a></p></section>"##).unwrap();
}

fn detail(out: &mut String, p: &Product, id: usize, g: &Group, links: &Links) {
    write!(
        out,
        r##"<section class="view" id="task-{id}"><a href="#overview">All improvements</a>
        <div class="overline">{} / Task {id} / P{}</div><h1>{}</h1>"##,
        esc(&p.name),
        g.priority,
        esc(&g.task)
    )
    .unwrap();
    if !g.page.is_empty() {
        write!(out, "<p>Target page · {}</p>", links.anchor(&g.page, "")).unwrap();
    }
    write!(out, "<h2>Proposed change</h2><p>{}</p>", esc(&g.action)).unwrap();
    if !g.checks.is_empty() {
        write!(
            out,
            "<details><summary>Page checks ({})</summary>",
            g.checks.len()
        )
        .unwrap();
        for check in &g.checks {
            write!(
                out,
                "<article class='panel check'><strong>{}</strong>",
                esc(&check.finding)
            )
            .unwrap();
            for (name, url) in [
                ("Source", &check.page),
                ("Current", &check.current),
                ("Proposed", &check.proposed),
            ] {
                if !url.is_empty() {
                    write!(out, "<div>{name} · {}</div>", links.anchor(url, "")).unwrap();
                }
            }
            out.push_str("</article>");
        }
        out.push_str("</details>");
    }
    out.push_str("<h2>Search evidence</h2><p>Select a prompt for the exact results and previous checks.</p><div class='panel'>");
    for q in &g.queries {
        out.push_str(&prompt(p, q));
    }
    out.push_str("</div>");
    if !g.steps.is_empty() {
        out.push_str("<h2>Implementation</h2><ol class='steps'>");
        for s in &g.steps {
            write!(out, "<li>{}</li>", esc(s)).unwrap();
        }
        out.push_str("</ol>");
    }
    if !g.measure.is_empty() {
        write!(out, "<h2>How to verify</h2><p>{}</p>", esc(&g.measure)).unwrap();
    }
    out.push_str("</section>");
}

fn overview(
    out: &mut String,
    name: &str,
    counts: &Counts,
    rows: &str,
    tasks: usize,
    queries: usize,
) {
    let hits = counts.site + counts.listing;
    let scored = hits + counts.missing;
    let (percent, rate) = if scored > 0 {
        let pct = 100.0 * hits as f64 / scored as f64;
        (pct, format!("{pct:.0}%"))
    } else {
        (0.0, "—".to_string())
    };
    let message = if scored == 0 {
        "Unscored".into()
    } else {
        format!("{hits} of {scored} scored searches")
    };
    write!(out,r##"<section id="overview">
        <div class="overline">{}</div><h1>Search visibility</h1>
        <div class="hero"><div class="ring" style="--pct:{percent}%"><b>{rate}</b></div>
        <div><h2>{message}</h2><div class="stats">{} site · {} listing only · {} missing</div>
        <div class="stats">{} prelaunch · {} untested</div></div>
        <a class="button" href="#searches">Browse searches ({queries})</a></div>
        <p>Latest observations · {} result links. Select a segment to open a search.</p>
        <h2>Proposed improvements ({tasks})</h2>
        <div class="legend"><span class="Site">Site</span><span class="Listing">Listing</span><span class="Missing">Missing</span><span class="Prelaunch">Prelaunch</span><span class="Untested">Untested</span></div>
        <div class="panel">{rows}</div></section>"##,esc(name),counts.site, counts.listing,counts.missing,counts.waiting,counts.untested,counts.links).unwrap();
}
pub fn render(a: &Audit, project: Option<&str>, full: bool) -> Result<String> {
    let filter = project.map(|s| a.product(s)).transpose()?;
    let name = filter.map_or(a.name.as_str(), |i| a.products[i].name.as_str());
    let links = Links { full };
    let mut out = format!(
        r##"<!doctype html><html lang="en"><head><meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta name="robots" content="noindex,nofollow">
        <meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
        <title>{} · Search visibility</title><style>{}</style></head>
        <body><header><nav><a href="#overview" class="brand"><svg viewBox="0 0 32 32" width="32" height="32" aria-hidden="true"><rect width="32" height="32" rx="8" fill="#103f38"/><path stroke="#a5efba" stroke-width="4" d="M9 23V13M16 23V7M23 23V10"/></svg>Open Search CRM</a>
        <a href="#overview">Overview</a><a href="#searches">Searches</a><a href="#method">Method</a></nav></header><main>"##,
        esc(name),
        include_str!("review.css")
    );
    let mut total = Counts::default();
    let mut rows = String::new();
    let mut list = String::from(
        r#"<section id="searches" class="view"><h1>Search evidence</h1>
        <p>Choose a prompt to inspect its sources, dates and complete result history.</p>
        <div class="filter"><input type="radio" name="show" id="all" checked><label for="all">All</label>
        <input type="radio" name="show" id="found"><label for="found">Found</label>
        <input type="radio" name="show" id="missing"><label for="missing">Missing</label>
        <input type="radio" name="show" id="other"><label for="other">Unscored</label>"#,
    );
    let mut queries = 0;
    let mut tasks = 0;
    for (index, g) in order(a)
        .into_iter()
        .filter(|(_, g)| filter.is_none_or(|i| i == g.product))
    {
        let id = index + 1;
        let p = &a.products[g.product];
        tasks += 1;
        queries += g.queries.len();
        let topic = format!("{} · {}", esc(&p.name), esc(&g.topic));
        let mut segments = String::new();
        let mut group = Counts::default();
        write!(
            list,
            r##"<article><h2><a href="#task-{id}">{topic}</a></h2><div class="panel">"##
        )
        .unwrap();
        detail(&mut out, p, id, g, &links);
        for q in &g.queries {
            total.include(p, q);
            group.include(p, q);
            let state = label(p.state(q.runs.last()));
            write!(segments,r##"<a class="{state}" href="#search-{}" title="#{} · {} · {state}" aria-label="Search {} · {} · {state}"></a>"##,q.id,q.id,esc(&q.q),q.id,esc(&q.q)).unwrap();
            list.push_str(&prompt(p, q));
            history(&mut out, p, id, q, &links);
        }
        list.push_str("</div></article>");
        write!(rows,r##"<article class="row task"><span class="priority p{}">P{}</span>
            <div><small>{topic}</small><a class="title" href="#task-{id}">{}</a></div>
            <div class="score"><small>{}</small><div class="segments">{segments}</div></div>
            <a class="button" href="#task-{id}" aria-label="View evidence for task {id}">View evidence</a></article>"##,g.priority,g.priority,esc(&g.task),group.score()).unwrap();
    }
    ensure!(tasks > 0, "No matching tasks");
    list.push_str("<p class='empty'>No searches in this category.</p>");
    out.push_str(&list);
    out.push_str(r#"</div></section><section id="method" class="view"><h1>How to read the report</h1>
        <h2>Visibility</h2><p>Each prompt counts once using its last recorded run. A site match takes precedence over a listing. Missing means neither appeared. Prelaunch and untested prompts stay outside the denominator. The current matching rules apply to prior runs.</p>
        <h2>Evidence</h2><p>Each recorded run lists links in returned order. Titles, summaries and page checks are supplied by the researcher when available. They are separate from calculated matches. Live pages may have changed. A sample cannot establish search volume, Google position or why a page was absent.</p>
        <h2>Follow-up</h2><p>Repeat the same prompts after recrawl. Compare impressions, clicks and completed outcomes for 28 days before and after the change.</p></section>"#);
    overview(&mut out, name, &total, &rows, tasks, queries);
    let note = if full {
        "Full URLs included."
    } else {
        "Link parameters and fragments omitted."
    };
    write!(out,r##"</main><footer>Open Search CRM · {note} <a href="#method">Method &amp; limits</a></footer></body></html>"##).unwrap();
    Ok(out)
}
