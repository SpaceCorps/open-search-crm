# Search visibility review · 29 December 2026

Start with **obop**. Its [CRM page](https://obop.dev/apps/crm/) and [MCP guide](https://obop.dev/docs/agents/mcp/) exist, but none of the 25 unbranded searches returned a configured destination. Run URL Inspection before commissioning more articles. Space3d supplies a useful counterexample. Its [testing guide](https://space3d.dev/docs/testing/) and [million-instance demo](https://space3d.dev/blog/instancing-million-cubes-rust-wgpu/) appeared for specific technical questions.

## Baseline

| Product | Queries | Site present | Listing only | Neither | Result links |
|---|---:|---:|---:|---:|---:|
| SpaceCorps | 25 | 3 | 2 | 20 | 353 |
| obop | 25 | 0 | 0 | 25 | 355 |
| Space3d | 25 | 7 | 1 | 17 | 341 |
| Zombies by Sunday | 25 | — | — | Unscored | 351 |

**13 of 75** scored searches returned a matching link. The other 25 are a prelaunch watchlist. A [studio post](https://spacecorps.github.io/blog/game-promo-videos-reel-editor-rss-feeds.html) mentions the title. No dedicated page or store ID was verified. No title mention was found in the returned material for these 25 searches. Keep the product unscored until a destination is confirmed.

One independent ChatGPT web search per English prompt. No fixed search location or device. The final sample contains 1,400 returned links and 1,198 distinct URL strings. A single query may include duplicates, off-topic articles, other languages or multiple links to one domain. Each query counts once. The sample tests discoverability in this search tool. It cannot establish demand, Google positions, traffic, a causal explanation, or whether an assistant recommends the product. Short results are variable. The prompts are plausible hypotheses, including some deliberately narrow feature searches. They are not verified search-volume data.

## What appeared

- **SpaceCorps** surfaced for Steam launches (#2), Apple Silicon (#11), clan dungeons (#16), drone formations (#22) and offline production (#23). The broader new space MMORPG prompt (#1) missed. The returned [Steam listing](https://store.steampowered.com/app/2213580), [platform information](https://play.spacecorps.tech/about/) and [formation guide](https://play.spacecorps.tech/wiki/formations/) show three different paths into the game.
- **obop** missed even the MCP (#41) and approval (#42) prompts. Results included [Relaticle](https://relaticle.com/) and [a CRM approval guide](https://agentticcrm.com/en/seguridad/ia-aprobaciones-y-auditoria/). Examine how they explain the workflow and surface the same level of evidence for obop. Do not copy their text.
- **Space3d** matched #53, #56, #58, #59, #65, #66, #69 and #71. The general Rust engine (#51) and Bevy alternative (#52) searches missed. They returned pages such as [Fyrox on GitHub](https://github.com/FyroxEngine/Fyrox) and [a Rust engine roundup](https://www.hertiv.com/blog/rust-game-engines). GitHub appeared in 16 of 25 engine searches. Count each hostname at most once per query.
- **Zombies by Sunday** had results from Steam on 8 searches and Reddit on 16. The [outbreak-day question](https://www.reddit.com/r/gaming/comments/1sq2nm3/pc_zombie_outbreak_day_games/) is a useful audience research lead. Check what players actually ask before promising anything. No external outreach has been sent.

## First changes to test

| Destination | Evidence and proposal | Outcome to track |
|---|---|---|
| [obop CRM](https://obop.dev/apps/crm/) | The [homepage](https://obop.dev/) leads with a slogan. Give the app page the proposed title **Open-source CRM with quotes and invoicing – obop**. Walk one sample customer from lead to invoice, link the relevant screens and show which modules are available today. | Non-brand CRM impressions and sample workspace starts |
| [obop MCP](https://obop.dev/docs/agents/mcp/) | Add a reproducible masked lead lookup and an approval denial. Link it from the CRM page, README and assistant overview. Include prerequisites for trying the agent. | Queries #41–45 and clicks to setup |
| [SpaceCorps download](https://play.spacecorps.tech/) | The current title ends in “Download”. The raw HTML contains a hidden agent H1 before the player H1. Use one clear player heading, a descriptive free space MMO title, a play clip and a prominent link to the [existing comparison hub](https://play.spacecorps.tech/blog/2026-12-06-space-mmo-comparison/). Check the canonical after the old GitHub Pages redirect. | Queries #1–10, downloads and Steam referrals |
| [Space3d](https://space3d.dev/) | The title emphasizes Claude Code. Test **Space3d – Open-source Rust 3D game engine for Claude Code**. Link a documented comparison and the working [mobile example](https://space3d.dev/blog/rust-game-android-ios-space3d-main-macro/) from the overview. | Queries #51–55, clicks to getting started and repository visits |
| Zombies by Sunday | Publish a single crawlable page once approved, with a trailer, accurate status, confirmed platforms and one working follow or wishlist link. Link back from studio and store surfaces. Add matching URL rules before rechecking. | First indexed page, branded discovery control and qualified follows |

The evidence supports experiments. It does not show that a title, canonical or heading caused a miss. Keep the full set of 20 tasks in the CRM and avoid one page per keyword.

## Measurement plan

1. **Before editing**, capture the previous 28 days by page, query, country and device in [Search Console Performance](https://support.google.com/webmasters/answer/7576553?hl=en). Separate brand terms. Use [URL Inspection](https://support.google.com/webmasters/answer/9012289?hl=en) to check crawl access, rendered content and the selected canonical. If a target is excluded, investigate that first.
2. **During the first week**, assign an owner to each P1 task and record the deployment date, page and baseline in its notes. Review [Google’s title guidance](https://developers.google.com/search/docs/appearance/title-link). Keep public promises consistent with currently available features.
3. **After recrawl**, rerun the same IDs with the same provider. Repeat at 28 days and compare matched prompts and conversion events to the prior period. Check unchanged pages as a reference. Keep an evergreen query and a separate dated query for each new year so old results remain interpretable.
4. Use impression data to replace low-value hypotheses in a new cohort. Preserve old IDs and prior runs. Treat an isolated new match as a reason to retest. Verify sustained changes against first-party data.

All changes above are proposed. This audit had no access to private analytics and did not modify any of the four sites.
