use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use url::Url;

#[derive(Debug, Serialize, Deserialize)]
pub struct Audit {
    pub version: u8,
    pub name: String,
    pub products: Vec<Product>,
    pub groups: Vec<Group>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Product {
    pub name: String,
    pub site: Vec<String>,
    pub listing: Vec<String>,
    #[serde(default)]
    pub prelaunch: bool,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub product: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<PageCheck>,
    pub topic: String,
    pub priority: u8,
    #[serde(default)]
    pub page: String,
    pub task: String,
    pub action: String,
    pub queries: Vec<Query>,
    #[serde(default = "planned")]
    pub stage: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub contact: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub due: String,
    #[serde(default)]
    pub steps: Vec<String>,
    #[serde(default)]
    pub measure: String,
}
fn planned() -> String {
    "Planned".into()
}
pub const STAGES: [&str; 4] = ["Planned", "In progress", "Published", "Verified"];
#[derive(Debug, Serialize, Deserialize)]
pub struct Query {
    pub id: u32,
    pub q: String,
    pub runs: Vec<Run>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PageCheck {
    pub page: String,
    pub finding: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub current: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub proposed: String,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub titles: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    pub date: String,
    pub source: String,
    pub urls: Vec<String>,
    #[serde(default)]
    pub prelaunch: bool,
}

#[derive(Deserialize)]
struct Observation {
    id: u32,
    q: String,
    #[serde(flatten)]
    run: Run,
}
#[derive(Deserialize)]
struct Discovery {
    kind: String,
    product: String,
    topic: String,
    priority: u8,
    #[serde(default)]
    page: String,
    task: String,
    action: String,
    #[serde(default)]
    steps: Vec<String>,
    #[serde(default)]
    measure: String,
    queries: Vec<Proposal>,
    #[serde(default)]
    checks: Vec<PageCheck>,
}
#[derive(Deserialize)]
struct Proposal {
    q: String,
    #[serde(default)]
    runs: Vec<Run>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Site,
    Listing,
    Missing,
    Prelaunch,
    Untested,
}
impl State {
    pub fn hit(self) -> bool {
        matches!(self, Self::Site | Self::Listing)
    }
}
fn check_url(s: &str) -> Result<Url> {
    ensure!(
        !s.chars().any(|c| c.is_control() || c.is_whitespace()),
        "Invalid URL spacing"
    );
    let url = Url::parse(s).context("Invalid result or target URL")?;
    ensure!(
        matches!(url.scheme(), "http" | "https")
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none(),
        "Expected an HTTP(S) URL without credentials"
    );
    Ok(url)
}
fn parse_rule(rule: &str) -> Result<Url> {
    ensure!(
        !rule.is_empty() && !rule.contains(['?', '#', ':', '\\', '@']) && !rule.starts_with('/'),
        "Use a host or host/path rule"
    );
    check_url(&format!("https://{rule}"))
}
fn matches_any(url: &Url, rules: &[String]) -> bool {
    rules.iter().any(|r| {
        let Ok(target) = parse_rule(r) else {
            return false;
        };
        let prefix = target.path().trim_end_matches('/');
        target.host_str() == url.host_str()
            && target.port() == url.port()
            && url
                .path()
                .strip_prefix(prefix)
                .is_some_and(|tail| tail.is_empty() || tail.starts_with('/'))
    })
}
impl Product {
    pub fn classify(&self, s: &str) -> State {
        if let Ok(url) = check_url(s) {
            if matches_any(&url, &self.site) {
                return State::Site;
            }
            if matches_any(&url, &self.listing) {
                return State::Listing;
            }
        }
        State::Missing
    }
    pub fn state(&self, run: Option<&Run>) -> State {
        let Some(run) = run else {
            return State::Untested;
        };
        if run.prelaunch || (self.prelaunch && self.site.is_empty() && self.listing.is_empty()) {
            return State::Prelaunch;
        }
        let mut state = State::Missing;
        for url in &run.urls {
            match self.classify(url) {
                State::Site => return State::Site,
                State::Listing => state = State::Listing,
                _ => {}
            }
        }
        state
    }
}
pub fn valid_date(s: &str) -> bool {
    let format = time::macros::format_description!("[year]-[month]-[day]");
    s.len() == 10 && time::Date::parse(s, format).is_ok()
}
fn nonempty(s: &str) -> bool {
    !s.trim().is_empty() && !s.chars().any(char::is_control)
}
impl Audit {
    pub fn baseline() -> Result<Self> {
        Self::read(include_str!("../example.json"))
    }
    pub fn read(s: &str) -> Result<Self> {
        let audit: Self = serde_json::from_str(s.trim_start_matches('\u{feff}'))?;
        audit.validate()?;
        Ok(audit)
    }
    pub fn queries(&self) -> impl Iterator<Item = (&Product, &Group, &Query)> {
        self.groups.iter().flat_map(move |g| {
            g.queries
                .iter()
                .map(move |q| (&self.products[g.product], g, q))
        })
    }
    pub fn product(&self, name: &str) -> Result<usize> {
        self.products
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(name))
            .context("Unknown project. Use overview to list names.")
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1
                && nonempty(&self.name)
                && !self.products.is_empty()
                && !self.groups.is_empty(),
            "Expected a version 1 audit"
        );
        let mut names = HashSet::new();
        for p in &self.products {
            ensure!(
                nonempty(&p.name) && names.insert(p.name.to_lowercase()),
                "Missing or duplicate product"
            );
            ensure!(
                p.prelaunch || !p.site.is_empty() || !p.listing.is_empty(),
                "Set a matching rule or prelaunch"
            );
            for rule in p.site.iter().chain(&p.listing) {
                parse_rule(rule)?;
            }
        }
        let mut ids = HashSet::new();
        let mut prompts = HashSet::new();
        for g in &self.groups {
            ensure!(
                g.product < self.products.len()
                    && (1..=3).contains(&g.priority)
                    && !g.queries.is_empty()
                    && nonempty(&g.topic)
                    && nonempty(&g.task)
                    && !g.action.trim().is_empty(),
                "Invalid task, priority or product"
            );
            for check in &g.checks {
                ensure!(nonempty(&check.finding), "Missing page finding");
                check_url(&check.page)?;
                for url in [&check.current, &check.proposed] {
                    if !url.is_empty() {
                        check_url(url)?;
                    }
                }
            }
            if !g.page.is_empty() {
                check_url(&g.page)?;
            }
            ensure!(
                STAGES.contains(&g.stage.as_str()),
                "Stage must be one of {STAGES:?}"
            );
            ensure!(
                g.due.is_empty() || valid_date(&g.due),
                "Invalid due date. Use YYYY-MM-DD."
            );
            for q in &g.queries {
                ensure!(
                    q.id > 0 && ids.insert(q.id),
                    "Missing or duplicate ID {}",
                    q.id
                );
                let normalized =
                    q.q.split(|c: char| !c.is_alphanumeric())
                        .filter(|v| !v.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ")
                        .to_lowercase();
                ensure!(
                    nonempty(&q.q) && !normalized.is_empty() && prompts.insert(normalized),
                    "Empty or duplicate prompt {}",
                    q.id
                );
                let mut last = "";
                for run in &q.runs {
                    ensure!(
                        valid_date(&run.date)
                            && run.date.as_str() >= last
                            && nonempty(&run.source)
                            && !run.urls.is_empty(),
                        "Check date, source and results for query {}",
                        q.id
                    );
                    ensure!(
                        run.titles.is_empty() || run.titles.len() == run.urls.len(),
                        "Provide one title per URL or omit titles for query {}",
                        q.id
                    );
                    for url in &run.urls {
                        check_url(url)?;
                    }
                    last = &run.date;
                }
            }
        }
        Ok(())
    }
    pub fn observe(&mut self, id: u32, expected: Option<&str>, run: Run) -> Result<()> {
        let q = self
            .groups
            .iter_mut()
            .flat_map(|g| &mut g.queries)
            .find(|q| q.id == id)
            .context("Unknown query ID")?;
        ensure!(
            expected.is_none_or(|s| s == q.q),
            "Prompt mismatch for {id}"
        );
        // Optional annotations do not turn a repeat import into a new observation.
        ensure!(
            !q.runs.iter().any(|r| r.date == run.date
                && r.source == run.source
                && r.urls == run.urls
                && r.prelaunch == run.prelaunch),
            "Duplicate run for {id}"
        );
        q.runs.push(run);
        Ok(())
    }
    pub fn ingest(&mut self, s: &str) -> Result<()> {
        let s = s.trim_start_matches('\u{feff}').trim();
        if s.starts_with('[') {
            let runs: Vec<Observation> = serde_json::from_str(s)?;
            ensure!(!runs.is_empty(), "Empty recheck batch");
            for o in runs {
                self.observe(o.id, Some(&o.q), o.run)?
            }
        } else {
            let d: Discovery = serde_json::from_str(s).context(
                "Expected a discovery object or recheck array. Use restore for a full backup.",
            )?;
            if d.kind != "discovery" {
                bail!("Expected a discovery object")
            }
            let product = self.product(&d.product)?;
            let mut id = self
                .queries()
                .map(|(_, _, q)| q.id)
                .max()
                .unwrap_or_default();
            let mut queries = Vec::new();
            for entry in d.queries {
                id = id.checked_add(1).context("No more IDs")?;
                queries.push(Query {
                    id,
                    q: entry.q,
                    runs: entry.runs,
                });
            }
            self.groups.push(Group {
                product,
                topic: d.topic,
                checks: d.checks,
                priority: d.priority,
                page: d.page,
                task: d.task,
                action: d.action,
                queries,
                steps: d.steps,
                measure: d.measure,
                stage: planned(),
                owner: String::new(),
                contact: String::new(),
                notes: String::new(),
                due: String::new(),
            });
        }
        self.validate()
    }
}
