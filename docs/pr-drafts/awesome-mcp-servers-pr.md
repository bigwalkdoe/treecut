# awesome-mcp-servers PR Draft
**Target repo:** https://github.com/punkpeye/awesome-mcp-servers
**File to edit:** `README.md`
**Section:** `### 💻 <a name="developer-tools"></a>Developer Tools` (line ~1542)
**Insertion point:** after `baobabcat/demandscope` (line ~1573), before `bourhaouta/vscode-tailwindshades` (line ~1574) — alphabetical order (case-insensitive) by owner/repo.

## Lines to insert (in order)

```markdown
- [bigwalkdoe/treecut](https://github.com/bigwalkdoe/treecut) [![bigwalkdoe/treecut MCP server](https://glama.ai/mcp/servers/bigwalkdoe/treecut/badges/score.svg)](https://glama.ai/mcp/servers/bigwalkdoe/treecut) 🦀 🏠 🍎 🪟 🐧 - Precision AST & call-graph context slicer for AI coding agents: extracts target definitions, cross-file callers/callees (up to 4 hops), and Git-diff blast radius across 12 languages, with aliased-import resolution and token-savings telemetry.
- [bigwalkdoe/logcut](https://github.com/bigwalkdoe/logcut) 🦀 🏠 🍎 🪟 🐧 - Local-first runtime log, stacktrace, test, and compiler-error slicer for AI coding agents: live crash capture, NDJSON trace breadcrumbs, passing-test noise stripping, secrets redaction. (Glama badge to be added once listed.)
```

## PR body (ready to paste)

**Title:** Add treecut and logcut (the *cut Suite) to Developer Tools

**Body:**

## What
Adds two local-first Rust MCP servers to the Developer Tools section:

- **treecut** — AST & call-graph context slicer (`slice_symbol`, `slice_symbols`, `slice_changed_symbols`, `repo_skeleton`, `read_node`). Walks call graphs up to 4 hops, resolves aliased imports across 12 languages, reports token-savings telemetry. Already listed on Glama: https://glama.ai/mcp/servers/bigwalkdoe/treecut
- **logcut** — runtime log/stacktrace/test/compiler-error slicer (`slice_log`, `slice_test`, `slice_build`, `slice_container`, `slice_service`, `get_last_crash`). Live crash capture, NDJSON trace breadcrumbs, secrets redaction. crates.io: https://crates.io/crates/logcut

Together they cover the full debugging loop: crash → pinpoint → blast radius → fix, locally, no hosted calls.

## Checklist
- [x] Follows the existing entry format (link + Glama badge where available + emoji icons + one-line description)
- [x] Alphabetical placement within the Developer Tools section
- [x] No duplicate entries
- [ ] Glama badge for logcut (pending Glama listing; will update once listed)

## Links
- treecut: https://github.com/bigwalkdoe/treecut (crates.io: https://crates.io/crates/treecut)
- logcut: https://github.com/bigwalkdoe/logcut (crates.io: https://crates.io/crates/logcut)
- mcprush badge: https://mcprush.com/to/treecut-mcp?ref=badge

## Notes on the other two directory items

### 1. Glama
- treecut is already listed at https://glama.ai/mcp/servers/bigwalkdoe/treecut — update its description/metadata to mention logcut as the runtime half of the *cut Suite.
- Submit logcut via Glama's "publish" flow (https://glama.ai/mcp/servers → submit). Once approved, re-run this PR to add the Glama badge to the logcut entry.

### 2. Smithery
- Neither server is currently listed. Submit both via https://smithery.ai (publish flow), using each repo's MCP server config. After listing, add Smithery badges to the READMEs and the awesome-mcp-servers entries if desired.
