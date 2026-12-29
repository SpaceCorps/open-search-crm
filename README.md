# Open Search CRM

A Rust CLI for turning search results into a list of changes you can test. It includes a [100-query search audit](AUDIT.md) across four products, 1,400 result links, 20 tasks and a private local CRM. It runs offline. A web-enabled agent handles fresh searches.

## Install on Windows x64

Download `open-search-crm.exe` from the [latest release](https://github.com/SpaceCorps/open-search-crm/releases/latest). Verify its SHA-256 against the release checksum and check the Authenticode signature and timestamp before putting the executable on your PATH. The publisher is **SpaceCorps Technology AB**.

```powershell
Get-FileHash .\open-search-crm.exe -Algorithm SHA256
Get-AuthenticodeSignature .\open-search-crm.exe | Format-List Status,SignerCertificate,TimeStamperCertificate
```

## Start with a project

```text
open-search-crm
open-search-crm plan obop
open-search-crm plan --priority 1
open-search-crm fix 6
open-search-crm queries SpaceCorps
open-search-crm evidence 2
open-search-crm report -o review.md
```

The overview counts each checked query once. A site beats a listing such as Steam or GitHub. Missing means neither appeared. Prelaunch and untested samples stay out of the denominator. The initial searches are English-language ChatGPT web search samples, with no search volume or Google position data.

A **task ID** identifies an intervention. A **query ID** identifies a search. For example, task 6 addresses queries 26–30. `evidence` lists every returned link and prior run. `fix` shows the page, proposed edits, checks and metrics.

## Follow through

```text
open-search-crm tasks
open-search-crm update 6 --owner "Content lead" --stage "In progress" --due 2027-01-15
open-search-crm update 6 --notes "Confirm the trial flow before publishing"
open-search-crm brief --task 6 -o recheck.md
open-search-crm brief --discover obop -o discovery.md
open-search-crm import reviewed-batch.json
```

Give one brief to a web-enabled agent. Review the JSON it returns, then import it. A discovery adds a new task and assigns IDs. A recheck appends result history. See [the agent workflow](AGENTS.md). Use `record --help` for manual samples. No outreach or website changes are automated.

## Local data

`open-search-crm path` prints the data location. On Windows the default is `%LOCALAPPDATA%\open-search-crm\audit.json`. The embedded sample is used until the first change. Use `--data FILE` or `OPEN_SEARCH_CRM_DATA` for another workspace. Files are plain JSON. Keep notes, contacts, reports and backups private.

```text
open-search-crm export -o backup.json
open-search-crm --data second.local.json restore backup.json
open-search-crm --data second.local.json overview
```

Use `restore` with a previous version 1 browser export to migrate it. A full restore over saved data requires `--replace`. Output files must be new. Updates lock the workspace, validate the entire audit and replace the saved file atomically. Use `target` with a confirmed host or host/path, without a scheme. Matching respects exact hosts and path boundaries. New rules can reclassify prior links. Checks taken before a prelaunch target was added remain unscored.

## Build and verify

Use Rust stable and the checked-in lockfile. Windows builds require the MSVC tools and Windows SDK resource compiler. Source builds are unsigned. The signed release is a single Windows x64 binary.

```sh
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
cargo run --locked --release -- plan Space3d
docker build -t open-search-crm .
docker run --rm open-search-crm overview
```

The Linux container runs the CLI as a non-root user. Mount a writable directory at `/tmp/open-search-crm` for persistent data. It is a command-line process and does not expose a server.
