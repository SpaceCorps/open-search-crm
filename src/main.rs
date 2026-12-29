mod model;
mod report;
use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use model::{Audit, Run};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    version,
    about = "Search visibility, actionable fixes and a private local CRM"
)]
struct Cli {
    /// Alternate audit JSON. A new path starts with the embedded portfolio.
    #[arg(long, global = true, env = "OPEN_SEARCH_CRM_DATA")]
    data: Option<PathBuf>,
    /// Save output to a new file without overwriting existing files.
    #[arg(short, long, global = true)]
    output: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Cmd>,
}
#[derive(Subcommand)]
enum Cmd {
    /// Summarize the portfolio and show the next fix for each product.
    Overview,
    /// Show exact fixes and validation steps for a project or priority.
    Plan {
        project: Option<String>,
        #[arg(long,value_parser=clap::value_parser!(u8).range(1..=3))]
        priority: Option<u8>,
    },
    /// Inspect a single action by task number.
    Fix { id: usize },
    /// List tasks, owners, follow-up dates and progress.
    Tasks,
    /// List the original search prompts and latest results.
    Queries { project: Option<String> },
    /// Inspect the source links and observation history for a query.
    Evidence { id: u32 },
    /// Write Markdown by default, or an interactive, offline HTML review.
    Report {
        /// Include clickable tasks, prompts and result history, excluding private CRM fields.
        #[arg(long)]
        html: bool,
        /// Limit the HTML file to one project.
        #[arg(long, requires = "html")]
        project: Option<String>,
        /// Retain URL parameters and fragments. Only use after reviewing URLs for secrets.
        #[arg(long, requires = "html")]
        full_urls: bool,
    },
    /// Generate an agent handoff for a recheck or a new topic.
    Brief {
        #[arg(long, conflicts_with = "discover")]
        task: Option<usize>,
        #[arg(long)]
        discover: Option<String>,
    },
    /// Append a validated recheck array or a discovery object.
    Import { file: PathBuf },
    /// Record one new sample. Supply one or more result URLs.
    Record {
        id: u32,
        #[arg(long)]
        date: String,
        #[arg(long)]
        source: String,
        #[arg(required = true)]
        urls: Vec<String>,
    },
    /// Update a CRM task. Use YYYY-MM-DD for the follow-up date.
    Update {
        id: usize,
        #[arg(long)]
        owner: Option<String>,
        #[arg(long)]
        contact: Option<String>,
        #[arg(long)]
        due: Option<String>,
        #[arg(long)]
        stage: Option<String>,
        #[arg(long)]
        notes: Option<String>,
        #[arg(long)]
        page: Option<String>,
        #[arg(long)]
        priority: Option<u8>,
    },
    /// Add an official host/path or listing for future matches.
    Target {
        project: String,
        #[arg(long, required_unless_present = "listing")]
        site: Option<String>,
        #[arg(long)]
        listing: Option<String>,
    },
    /// Print a full JSON backup including private CRM fields.
    Export,
    /// Load a full JSON backup. Replacing an existing file requires --replace.
    Restore {
        file: PathBuf,
        #[arg(long)]
        replace: bool,
    },
    /// Print the audit file location.
    Path,
}
fn default_file() -> Result<PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".local/share")))
        .context("Specify --data FILE")?;
    Ok(root.join("open-search-crm").join("audit.json"))
}
fn load(path: &Path) -> Result<Audit> {
    match fs::read_to_string(path) {
        Ok(s) => Audit::read(&s),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Audit::baseline(),
        Err(e) => Err(e.into()),
    }
}
fn write_new(path: &Path, txt: &str) -> Result<()> {
    let mut f =
        File::create_new(path).with_context(|| format!("Cannot create {}", path.display()))?;
    f.write_all(txt.as_bytes())?;
    f.sync_all()?;
    Ok(())
}
fn sidecar(path: &Path, ext: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(ext);
    PathBuf::from(name)
}
fn save(path: &Path, a: &Audit) -> Result<()> {
    a.validate()?;
    let json = serde_json::to_string_pretty(a)?;
    let tmp = sidecar(path, &format!(".{}.tmp", std::process::id()));
    write_new(&tmp, &json)?;
    let result = fs::rename(&tmp, path);
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.context("Could not replace the audit file")
}
fn run(cli: Cli) -> Result<()> {
    let path = match cli.data {
        Some(p) => p,
        None => default_file()?,
    };
    let cmd = cli.command.unwrap_or(Cmd::Overview);
    let writing = matches!(
        cmd,
        Cmd::Import { .. }
            | Cmd::Record { .. }
            | Cmd::Update { .. }
            | Cmd::Target { .. }
            | Cmd::Restore { .. }
    );
    let _lock = if writing {
        ensure!(cli.output.is_none(), "Use -o only with read commands");
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let f = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(sidecar(&path, ".lock"))?;
        f.try_lock()
            .context("Another process is updating the audit")?;
        Some(f)
    } else {
        None
    };
    let mut a = if let Cmd::Restore { file, replace } = &cmd {
        ensure!(
            *replace || !path.try_exists()?,
            "Export a backup first and specify --replace"
        );
        Audit::read(&fs::read_to_string(file)?)?
    } else {
        load(&path).with_context(|| format!("Reading {}", path.display()))?
    };
    let output = match cmd {
        Cmd::Overview => report::overview(&a),
        Cmd::Plan { project, priority } => report::plan(&a, project.as_deref(), priority)?,
        Cmd::Fix { id } => report::fix(&a, id)?,
        Cmd::Tasks => a
            .groups
            .iter()
            .enumerate()
            .map(|(i, g)| {
                format!(
                    "{}  P{}  {}  {}  {}  {}  {}\n",
                    i + 1,
                    g.priority,
                    a.products[g.product].name,
                    g.stage,
                    g.owner,
                    g.due,
                    g.task
                )
            })
            .collect(),
        Cmd::Queries { project } => {
            let p = project.map(|s| a.product(&s)).transpose()?;
            a.queries()
                .filter(|(_, g, _)| p.is_none_or(|i| i == g.product))
                .map(|(p, _, q)| {
                    format!(
                        "{}  {}  {:?}  {}\n",
                        q.id,
                        p.name,
                        p.state(q.runs.last()),
                        q.q
                    )
                })
                .collect()
        }
        Cmd::Evidence { id } => report::evidence(&a, id)?,
        Cmd::Report { html: false, .. } => report::report(&a)?,
        Cmd::Report {
            project, full_urls, ..
        } => report::html::render(&a, project.as_deref(), full_urls)?,
        Cmd::Brief { task, discover } => report::brief(&a, task, discover.as_deref())?,
        Cmd::Export => serde_json::to_string_pretty(&a)?,
        Cmd::Path => path.display().to_string(),
        Cmd::Restore { .. } => report::overview(&a),
        Cmd::Import { file } => {
            a.ingest(&fs::read_to_string(file)?)?;
            report::overview(&a)
        }
        Cmd::Record {
            id,
            date,
            source,
            urls,
        } => {
            a.observe(
                id,
                None,
                Run {
                    date,
                    source,
                    urls,
                    titles: vec![],
                    summary: String::new(),
                    prelaunch: false,
                },
            )?;
            report::evidence(&a, id)?
        }
        Cmd::Update {
            id,
            owner,
            contact,
            due,
            stage,
            notes,
            page,
            priority,
        } => {
            let g = a
                .groups
                .get_mut(id.checked_sub(1).context("Task IDs start at 1")?)
                .context("Unknown task ID")?;
            for (field, val) in [
                (&mut g.owner, owner),
                (&mut g.contact, contact),
                (&mut g.due, due),
                (&mut g.stage, stage),
                (&mut g.notes, notes),
                (&mut g.page, page),
            ] {
                if let Some(v) = val {
                    *field = v
                }
            }
            if let Some(n) = priority {
                g.priority = n
            }
            report::fix(&a, id)?
        }
        Cmd::Target {
            project,
            site,
            listing,
        } => {
            let i = a.product(&project)?;
            let p = &mut a.products[i];
            if p.prelaunch && p.site.is_empty() && p.listing.is_empty() {
                for g in a.groups.iter_mut().filter(|g| g.product == i) {
                    for q in &mut g.queries {
                        for run in &mut q.runs {
                            run.prelaunch = true;
                        }
                    }
                }
            }
            for (rules, value) in [(&mut p.site, site), (&mut p.listing, listing)] {
                if let Some(v) = value {
                    ensure!(!rules.contains(&v), "Already configured");
                    rules.push(v)
                }
            }
            p.prelaunch = false;
            format!(
                "Added matching rules for {project}. Earlier prelaunch checks stay unscored. Recheck after publication."
            )
        }
    };
    if writing {
        save(&path, &a)?;
        eprintln!("Saved {}", path.display())
    }
    if let Some(file) = cli.output {
        ensure!(file != path, "Use restore to replace the audit");
        write_new(&file, &output)?;
        eprintln!("Wrote {}", file.display());
    } else if let Err(e) = writeln!(io::stdout().lock(), "{}", output.trim_end())
        && e.kind() != io::ErrorKind::BrokenPipe
    {
        return Err(e.into());
    }
    Ok(())
}
fn main() -> Result<()> {
    run(Cli::parse())
}
