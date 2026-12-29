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
