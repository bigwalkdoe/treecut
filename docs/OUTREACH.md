# Outreach & Distribution

Ready-to-use copy for listing treecut in MCP directories and posting the demo.

## MCP Registry (done)

- **Status:** Published
- **Name:** `io.github.bigwalkdoe/treecut`
- **Version:** `0.4.4`
- **Registry:** https://registry.modelcontextprotocol.io

## Directory submissions (manual/web)

### Copy/paste listing

```text
treecut — local-first AST & call-graph context slicer for AI coding agents. Tree-sitter parsing, SQLite mtime cache, git-diff blast radius, transitive traversal (depth/direction), monorepo scope filtering, and token-savings stats. Dual MCP stdio server + CLI.

Repo: https://github.com/bigwalkdoe/treecut
Crates: https://crates.io/crates/treecut
Docs: https://docs.rs/treecut
Install: cargo install treecut  # or brew install bigwalkdoe/tap/treecut
Quick setup: treecut init --claude|--cursor|--opencode|--all

MCP config:
{
  "mcpServers": {
    "treecut": {
      "command": "treecut",
      "args": ["mcp"]
    }
  }
}
```

### Targets

- **Glama:** https://glama.ai/mcp/servers (web submission; create listing first)
- **Smithery:** https://smithery.ai/ (web submission/publish flow)
- **punkpeye/awesome-mcp-servers:** https://github.com/punkpeye/awesome-mcp-servers  
  - Note: CONTRIBUTING requires a Glama listing backlink before PR merge (backlink from repo/site or badge in README; mention in PR).
- **wong2/awesome-mcp-servers:** https://github.com/wong2/awesome-mcp-servers
- **TensorBlock/awesome-mcp-servers:** https://github.com/TensorBlock/awesome-mcp-servers

### Awesome-list PR draft (adjust to each repo’s format)

```text
Add treecut - local AST/call-graph context slicer MCP server

- Repo: https://github.com/bigwalkdoe/treecut
- MCP name: io.github.bigwalkdoe/treecut
- Install: cargo install treecut (or brew install bigwalkdoe/tap/treecut)
- Quick setup: treecut init --claude|--cursor|--opencode|--all
- Glama listing: <add link after Glama submission>

Suggested entry (Developer Tools / Code Analysis):
- [treecut](https://github.com/bigwalkdoe/treecut) - Local-first AST/call-graph context slicer for AI coding agents. Tree-sitter parsing, SQLite cache, git-diff blast radius, transitive traversal, and token-savings stats; MCP stdio + CLI.
```

## Demo post (manual/web)

- **Asset:** `assets/reel.gif` (9:16, generated via `vhs reel.tape`)
- **Caption:**

```text
treecut v0.4.x — stop dumping whole files into agent context. AST symbol slicing + transitive call-graph traversal (--depth 2 --direction both) + git-diff blast radius + token-savings stats. Rust, MCP + CLI.

https://github.com/bigwalkdoe/treecut
https://crates.io/crates/treecut
```

- **Targets:** X, r/rust, r/LocalLLaMA, YouTube Shorts/Reels

## logcut (sibling tool)

logcut is the runtime half of the same local-first story: stacktrace, log, test, and compiler-error slicing with exact `path:line` context. Its listing copy, directory targets, and reply drafts live in [logcut/docs/OUTREACH.md](https://github.com/bigwalkdoe/logcut/blob/main/docs/OUTREACH.md). Both binaries plus shared agent setup install through [agentcut](https://github.com/bigwalkdoe/agentcut).

## Release/ops checklist

- [x] v0.4.4 GitHub Release + cargo-dist artifacts green (including Homebrew publish)
- [x] crates.io published (0.4.4)
- [x] Homebrew tap updated (0.4.4)
- [x] MCP Registry published (io.github.bigwalkdoe/treecut@0.4.4)
- [x] GitHub topics set (mcp, mcp-server, tree-sitter, ast, rust, cli, ai-agents, opencode, claude-code, cursor)
- [x] GitHub Discussions enabled; welcome thread created (pin manually in UI)

## Deferred (later)

- [ ] Glama listing (web submission)
- [ ] Smithery listing (web submission)
- [ ] Awesome MCP list PR(s) — note punkpeye/awesome-mcp-servers requires Glama backlink before merge
- [ ] Demo post(s) (X, r/rust, r/LocalLLaMA, Shorts/Reels) using `assets/reel.gif`
- [ ] Upload 1280x640 social preview image in GitHub repo settings
