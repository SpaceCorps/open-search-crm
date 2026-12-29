# Open Search CRM

A local-first research notebook for the question “Which customer searches actually lead to our products?”

The included [search audit](AUDIT.md) covers 100 English discovery queries, 1,400 result links, four products and 20 follow-up tasks. Open a row to inspect the actual evidence, log another search or assign the related action. The example is a dated sample, with no live rank or search-volume feed.

## Run

With Node.js 24+ installed, no packages are needed for the portable version.

```sh
node offline.js
```

Open `.local/index.html` in a modern browser. For local development with [Vite+](https://viteplus.dev/guide/) use `vp install --frozen-lockfile` then `vp dev`. For a container, build the Dockerfile and use port 8080.

```sh
docker build -t open-search-crm .
docker run --rm -p 127.0.0.1:8080:8080 open-search-crm
```

The CRM stores changes in this browser on this origin. There is no backend, shared account, telemetry or built-in search API. Browsers can restrict persistence for local files. **Export a backup** before moving a file, changing origins or clearing browser data. Backups contain notes and contacts. Keep them private. Share only the agent brief after reviewing its prompts and URL rules. Opening a result or Google link takes you to an external site.

## Work with an agent

1. Select **Agent brief**. Give the Markdown to a web-enabled agent. By default it proposes and researches a new topic with five queries. Ask it to recheck specific IDs to append new observations instead.
2. Review the JSON it returns, including links, dates and product fit. **Import** adds a discovery object or an array of rechecks. A complete audit file replaces your current workspace after confirmation.
3. In **Action plan**, set owner, priority, stage, contact, target URL, notes and follow-up date. A topic groups queries that can share one intervention. Follow-up dates are for tracking only.
4. Recheck after publication. The most recent recorded sample drives the overview. Open a query for its full history.

[Agent instructions](AGENTS.md) describe the formats. To start another portfolio, edit a private copy of [example.json](example.json). Products have exact hosts and optional path prefixes in `site` and `listing`. Use `example.org/docs` without a scheme. Include each subdomain explicitly. Groups reference a zero-based product index. A query needs a unique positive integer `id`, distinct `q` and an array of `runs`, empty before the first check. Validation rejects duplicate prompts and invalid URLs.

## Reproduce from the command line

```sh
node cli.js report example.json
node cli.js brief example.json
node cli.js append example.json .local/batch.json .local/next.json
node cli.js report .local/next.json
```

The last two commands assume a reviewed agent batch saved under `.local`. The output must be a new file. CLI operations use JSON on disk. Export browser changes first and import the updated file to sync. Run `node --test`, `vp lint .`, `vp build` and `node offline.js` to verify changes.

## How to read results

**Site** includes matching first-party pages. **Listing** counts a matching third-party destination such as Steam or GitHub when the site was absent. **Missing** means neither appeared. **Prelaunch** is unscored until matching rules are configured. **Untested** has no run. Matching uses URL host and path boundaries. Mentions without matching links, scraped copies and unconfigured aliases do not count. Changing URL rules reclassifies historical samples, so export a snapshot first.
