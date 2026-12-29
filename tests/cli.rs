use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "open-search-crm-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn call(&self, args: &[&str], ok: bool) -> String {
        let r = Command::new(env!("CARGO_BIN_EXE_open-search-crm"))
            .current_dir(&self.0)
            .args(["--data", "audit.json"])
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            r.status.success(),
            ok,
            "{args:?} {}",
            String::from_utf8_lossy(&r.stderr)
        );
        String::from_utf8(if ok { r.stdout } else { r.stderr }).unwrap()
    }
    fn run(&self, args: &[&str]) -> String {
        self.call(args, true)
    }
    fn put(&self, json: &str) {
        fs::write(self.0.join("batch.json"), json).unwrap()
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn baseline_and_fixes() {
    let c = Case::new();
    let s = c.run(&[]);
    for marker in [
        "100 queries",
        "1400 result links",
        "13/75",
        "5/25",
        "8/25",
        "Unscored",
    ] {
        assert!(s.contains(marker), "{s}")
    }
    assert_eq!(c.run(&["queries", "obop"]).lines().count(), 25);
    let s = c.run(&["report"]);
    assert_eq!(s.matches("**Verify**").count(), 20);
    assert_eq!(s.matches("### Task ").count(), 20);
    assert!(c.run(&["fix", "6"]).contains("/apps/invoicing/"));
    assert!(c.run(&["evidence", "2"]).contains("2213580"));
    c.call(&["fix", "0"], false);
    assert!(!c.0.join("audit.json").exists());
}
#[test]
fn crm_and_backup() {
    let c = Case::new();
    c.run(&[
        "update",
        "6",
        "--owner",
        "Owner",
        "--stage",
        "In progress",
        "--due",
        "2027-02-01",
        "--contact",
        "Private marker",
        "--notes",
        "Keep this",
    ]);
    assert!(c.run(&["tasks"]).contains("In progress  Owner"));
    assert!(!c.run(&["brief", "--task", "6"]).contains("Private marker"));
    c.run(&["export", "-o", "snapshot.json"]);
    c.call(&["export", "-o", "snapshot.json"], false);
    c.run(&["update", "6", "--notes", "Changed"]);
    c.call(&["restore", "snapshot.json"], false);
    c.run(&["restore", "snapshot.json", "--replace"]);
    assert!(c.run(&["fix", "6"]).contains("Keep this"));
}
#[test]
fn rechecks_and_boundaries() {
    let c = Case::new();
    let record = |url| {
        c.run(&[
            "record",
            "1",
            "--date",
            "2027-01-30",
            "--source",
            "fixture",
            url,
        ])
    };
    assert!(record("https://play.spacecorps.tech.example.org/").contains("fixture · Missing"));
    assert!(record("https://store.steampowered.com/app/22135801/").contains("fixture · Missing"));
    assert!(
        record("https://store.steampowered.com/app/2213580/?q=1").contains("fixture · Listing")
    );
    assert!(record("https://play.spacecorps.tech/a").contains("fixture · Site"));
    assert!(c.run(&["fix", "1"]).contains("previously Listing"));
    assert!(c.run(&[]).contains("14/75"));
}
#[test]
fn failure_does_not_change_data() {
    let c = Case::new();
    c.run(&["update", "1", "--owner", "Test"]);
    let before = c.run(&["export"]);
    c.put(r#"[{"id":1,"q":"new space MMORPGs to play in 2026","date":"2027-02-01","source":"test","urls":["https://example.org"]},{"id":2,"q":"wrong","date":"2027-02-01","source":"test","urls":["https://example.org"]}]"#);
    c.call(&["import", "batch.json"], false);
    c.call(&["update", "2", "--due", "2027-02-29"], false);
    c.call(
        &[
            "record",
            "1",
            "--date",
            "2027-02-01",
            "--source",
            "test",
            "file:///etc/hosts",
        ],
        false,
    );
    c.call(
        &[
            "record",
            "1",
            "--date",
            "2026-01-01",
            "--source",
            "test",
            "https://example.org",
        ],
        false,
    );
    assert_eq!(before, c.run(&["export"]));
}
#[test]
fn discovery_and_agent_batch() {
    let c = Case::new();
    c.put(r#"{"kind":"discovery","product":"obop","topic":"new","task":"review","priority":2,"action":"Check a new question","queries":[{"q":"A distinct question?"}]}"#);
    c.run(&["import", "batch.json"]);
    c.call(&["import", "batch.json"], false);
    assert!(c.run(&["queries"]).contains("101  obop  Untested"));
    c.put(r#"[{"id":101,"q":"A distinct question?","date":"2027-01-01","source":"test","urls":["https://obop.dev/"]}]"#);
    c.run(&["import", "batch.json"]);
    c.call(&["import", "batch.json"], false);
    assert!(c.run(&["evidence", "101"]).contains("test · Site"));
    c.run(&["target", "Zombies by Sunday", "--site", "example.org/game"]);
    assert!(c.run(&[]).contains("14/76"));
    c.run(&[
        "record",
        "76",
        "--date",
        "2027-01-30",
        "--source",
        "fixture",
        "https://example.org/game",
    ]);
    assert!(c.run(&[]).contains("15/77"));
}
#[test]
fn interactive_report_scope_privacy_and_history() {
    let c = Case::new();
    assert!(
        c.run(&["report", "--html"])
            .contains("13 of 75 scored searches")
    );
    c.run(&[
        "update",
        "1",
        "--contact",
        "secret-contact",
        "--owner",
        "secret-owner",
        "--notes",
        "secret-notes",
        "--due",
        "2040-04-04",
    ]);
    c.call(&["report", "--project", "obop"], false);
    c.call(&["report", "--html", "--project", "unknown"], false);
    c.put(r#"[{"id":1,"q":"new space MMORPGs to play in 2026","date":"2027-01-03","source":"<test>","urls":["https://elsewhere.test/one?token=hidden","https://play.spacecorps.tech/two#secret-frag"],"titles":["First <script>alert(1)</script>","Second & last"],"summary":"Example </blockquote><img src=x>"}]"#);
    c.run(&["import", "batch.json"]);
    let before = c.run(&["export"]);
    c.run(&[
        "report",
        "--html",
        "--project",
        "spacecorps",
        "-o",
        "review.html",
    ]);
    let page = fs::read_to_string(c.0.join("review.html")).unwrap();
    c.call(&["report", "--html", "-o", "review.html"], false);
    assert_eq!(page, fs::read_to_string(c.0.join("review.html")).unwrap());
    assert_eq!(before, c.run(&["export"]));
    for private in [
        "secret-contact",
        "secret-owner",
        "secret-notes",
        "2040-04-04",
        "?token=hidden",
        "#secret-frag",
        "<script",
        "<img",
        "id=\"task-6\"",
        "id=\"search-26\"",
    ] {
        assert!(!page.contains(private), "{private}");
    }
    for needle in [
        "&lt;test&gt;",
        "Second &amp; last",
        "Example &lt;/blockquote&gt;",
        "id=\"task-1\"",
        "href=\"#search-1\"",
        "Earlier ·",
        "Latest · 2027-01-03",
    ] {
        assert!(page.contains(needle), "{needle}");
    }
    assert!(
        page.find("elsewhere.test/one").unwrap() < page.find("play.spacecorps.tech/two").unwrap()
    );
    assert_eq!(page.matches("id=\"search-").count(), 25);
    let full = c.run(&["report", "--html", "--full-urls"]);
    assert!(full.contains("?token=hidden"));
    assert!(full.contains("#secret-frag"));
    assert_eq!(full.matches("id=\"task-").count(), 20);
    assert_eq!(full.matches("id=\"search-").count(), 100);
    assert!(full.contains("14 of 75 scored searches"));
    assert!(c.run(&["overview"]).contains("14/75"));
    for href in full.split("href=\"#").skip(1) {
        let id = href.split('"').next().unwrap();
        assert_eq!(full.matches(&format!("id=\"{id}\"")).count(), 1, "{id}");
    }
}

#[test]
fn html_validates_public_evidence_and_unscored_projects() {
    let c = Case::new();
    let data = r#"{"kind":"discovery","product":"Zombies by Sunday","topic":"<unsafe>","task":"Try <script>","priority":2,"action":"Check & verify","checks":[{"page":"https://example.org/article","current":"https://example.org/old","proposed":"https://example.org/new","finding":"There was a 404 <here>"}],"queries":[{"q":"Unusual test question?"}]}"#;
    c.put(&data.replace("https://example.org/new", "javascript:alert(1)"));
    c.call(&["import", "batch.json"], false);
    c.put(data);
    c.run(&["import", "batch.json"]);
    let page = c.run(&["report", "--html", "--project", "Zombies by Sunday"]);
    for needle in [
        "Unscored",
        "25 prelaunch · 1 untested",
        "&lt;unsafe&gt;",
        "Try &lt;script&gt;",
        "There was a 404 &lt;here&gt;",
        "https://example.org/new",
        "No results have been recorded",
    ] {
        assert!(page.contains(needle), "{needle}");
    }
    c.put(r#"[{"id":101,"q":"Unusual test question?","date":"2027-01-01","source":"test","urls":["https://example.org"],"titles":["extra","bad"]}]"#);
    assert!(
        c.call(&["import", "batch.json"], false)
            .contains("one title per URL")
    );
}
