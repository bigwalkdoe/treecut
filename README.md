<div align="center">

# `treecut`

**Local-First AST, Call-Graph & Git-Diff Context Slicing for AI Coding Agents**

[![Crates.io](https://img.shields.io/crates/v/treecut.svg)](https://crates.io/crates/treecut)
[![docs.rs](https://docs.rs/treecut/badge.svg)](https://docs.rs/treecut)
[![CI](https://github.com/bigwalkdoe/treecut/actions/workflows/ci.yml/badge.svg)](https://github.com/bigwalkdoe/treecut/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](#license)
[![Built With Rust](https://img.shields.io/badge/built_with-Rust-CE422B.svg)](https://rust-lang.org)
[![Tree-sitter](https://img.shields.io/badge/tree--sitter-12_languages-2ea44f.svg)](https://tree-sitter.github.io)
[![MCP Compatible](https://img.shields.io/badge/MCP-compatible-8A2BE2.svg)](https://modelcontextprotocol.io)
[![MCP Registry](https://img.shields.io/badge/MCP_Registry-listed-4B5563.svg)](https://registry.modelcontextprotocol.io)
[![Homebrew](https://img.shields.io/badge/Homebrew-bigwalkdoe%2Ftap-FBB040.svg)](https://github.com/bigwalkdoe/homebrew-tap)

[![treecut MCP on mcprush](https://mcprush.com/badge/treecut-mcp/score.svg)](https://mcprush.com/to/treecut-mcp?ref=badge)

Stop dumping 1,500-line files into your LLM's context window.<br/>
`treecut` keeps the exact definitions, callers, callees, and Git-diff blast radius your agent needs, and drops the rest.

[Why treecut?](#why-treecut) • [Quickstart](#quickstart) • [MCP Setup](#mcp-server-setup) • [CLI Usage](#cli-usage) • [Architecture](#architecture)

MCP Registry: `mcp-name: io.github.bigwalkdoe/treecut`

</div>

```text
$ treecut slice read_node --stats
--- src/core/slicer.rs:535-600 [read_node] ---
 535: pub fn read_node(args: &ReadNodeArgs) -> Result<ToolOutput> {
 ... definition + cross-file callers only ...

=== Slice Statistics ===
Files matched:       2
Full files (bytes):  157841
Sliced output (bytes): 932
Est. tokens saved:   39227
Reduction:           99.4%
```

`--stats` reports size/token savings to `stderr`, so sliced source on `stdout` stays pipe-safe.

<div align="center">
  <img src="assets/demo.gif" alt="treecut demo: compressed repo maps, symbol slicing, transitive call graphs, and git-diff blast radius" width="960" />
  <br/>
  <sub>High-resolution demo: AST slicing, call-graph traversal, and git-diff blast radius in one local binary.</sub>
</div>

---

## Why `treecut`?

AI coding agents lose accuracy and burn tokens when they `grep` blindly or read whole files to trace one symbol. `treecut` is one local Rust binary with two interfaces over the same core: an MCP server for AI hosts and a CLI for terminal pipelines.

• **Surgical Symbol Slicing (`slice_symbol` / `slice_symbols`)**: Extract a definition plus cross-file call sites/callers (or multiple symbols in one call) with overlapping context deduped.
• **Git-Diff Blast Radius (`slice_changed_symbols` / `diff-slice`)**: Intersect `git diff` hunks with AST spans to return changed symbols and their impacted callers.
• **Transitive Call Graph (`--depth`, `--direction`)**: Walk callers/callees/both up to 4 hops with hop-grouped output and safe cycle handling.
• **Compressed Repo Maps (`repo_skeleton` / `map`)**: Generate token-budgeted skeletons with function bodies stripped out.
• **Import Alias Resolution**: Resolves aliased imports across files (Rust, TypeScript/JS, Python, Go, C#) and annotates call sites with `(via alias <name>)`.
• **Monorepo-Safe Scope & Filters (`--scope`, `--include`/`--exclude`)**: Narrow work to a workspace/subdir while sharing the root `.treecut/cache.db`.
• **Incremental SQLite Cache**: Reuses unchanged parses via `.treecut/cache.db` (mtime/size + content hash/schema validation) for fast repeated slices.
• **12 Languages, Zero Config**: Native `tree-sitter` support for Rust, Python, TypeScript/TSX, Go, Java, C/C++, JavaScript/JSX, C#, Ruby, PHP, Swift, and Bash/Shell.
• **Token-Savings Telemetry (`--stats`)**: Reports scanned/matched files, bytes, estimated tokens saved, and reduction to `stderr`.
• **Built to Pair with logcut**: [`logcut`](https://github.com/bigwalkdoe/logcut) explains what broke at runtime; `treecut` maps the code paths to change. Use them together via [`agentcut`](https://github.com/bigwalkdoe/agentcut).

---

## Quickstart

### Install via Cargo

```bash
cargo install treecut
```

For a one-command install of both treecut and logcut with shared agent setup, see [agentcut](https://github.com/bigwalkdoe/agentcut).

### Shell installer (macOS/Linux)

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/bigwalkdoe/treecut/releases/latest/download/treecut-installer.sh | sh
```

### PowerShell installer (Windows)

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/bigwalkdoe/treecut/releases/latest/download/treecut-installer.ps1 | iex"
```

### Homebrew (macOS/Linux)

```bash
brew install bigwalkdoe/tap/treecut
```

### Prebuilt releases

Prebuilt archives for Linux, macOS, and Windows are published on [GitHub Releases](https://github.com/bigwalkdoe/treecut/releases) (each with checksums). The shell/PowerShell installers above pull the latest release automatically.

> Homebrew tap: [`bigwalkdoe/homebrew-tap`](https://github.com/bigwalkdoe/homebrew-tap). Future cargo-dist releases can publish formula updates automatically when the release token has write access to the tap repo.

### Build from Source

```bash
git clone https://github.com/bigwalkdoe/treecut.git
cd treecut
cargo install --path .
```

> **Minimal MCP-only build** (excludes HTTP/LLM client dependencies):
> ```bash
> cargo install --path . --no-default-features --features mcp
> ```

---

## MCP Server Setup

`treecut mcp` speaks JSON-RPC 2.0 over `stdio` (no daemons, no API keys). JSON-RPC stays on `stdout`; diagnostics go to `stderr`.

### Quick setup (`treecut init`)

```bash
treecut init --all          # or --opencode / --claude / --cursor
```

| Host | Server config | Slash command |
| --- | --- | --- |
| OpenCode | `opencode.json` | `.opencode/commands/slice.md` |
| Claude Code | `.mcp.json` | `.claude/commands/slice.md` |
| Cursor | `.cursor/mcp.json` | `.cursor/commands/slice.md` |

<details>
<summary>Manual config snippets</summary>

#### OpenCode (`opencode.json`)

```json
{
  "$schema": "https://opencode.ai",
  "mcp": {
    "treecut": {
      "type": "local",
      "command": ["treecut", "mcp"],
      "enabled": true
    }
  }
}
```

#### Claude Code (`~/.claude.json` or `.mcp.json`)

```json
{
  "mcpServers": {
    "treecut": {
      "command": "treecut",
      "args": ["mcp"]
    }
  }
}
```

#### Cursor (`.cursor/mcp.json`)

```json
{
  "mcpServers": {
    "treecut": {
      "command": "treecut",
      "args": ["mcp"]
    }
  }
}
```

</details>

### Exposed MCP Tools

| Tool | Purpose | Key Arguments |
| :--- | :--- | :--- |
| `repo_skeleton` | Compressed codebase signature map | `root`, `max_depth`, `max_chars`, `stats`, `scope`, `include` |
| `slice_symbol` | Full definition + cross-file call sites | `symbol`, `root`, `context_lines`, `max_chars`, `stats`, `depth`, `direction`, `scope`, `include` |
| `slice_symbols` | Batch slice multiple symbols in one call | `symbols[]`, `root`, `context_lines`, `max_chars`, `stats`, `depth`, `direction`, `scope`, `include` |
| `slice_changed_symbols` | Modified AST symbols in Git diff + callers | `root`, `base_ref`, `include_callers`, `max_chars`, `stats`, `depth`, `direction`, `scope`, `include` |
| `read_node` | Line-bounded precision source reader | `path`, `start_line`, `end_line` |

**New v0.4.0 arguments**: `depth` (1-4, default 1), `direction` ("callers" | "callees" | "both", default "callers"), `scope` (sub-directory filter), `include` (glob patterns to exclude).

---

## CLI Usage

Use `treecut` directly in terminal pipelines, Git hooks, or standalone agentic debugging sessions.

### Deterministic Context Commands (No LLM Required)

```bash
# Generate a compressed repository skeleton (up to 12k chars)
treecut map --depth 3 --max-chars 12000

# Scope to a monorepo workspace (e.g., crates/auth) while sharing root cache
treecut map --scope crates/auth

# Exclude test files from skeleton/map
treecut map --include "*_test.rs" --include "*.spec.ts"

# Slice one or more symbols' definitions and all call sites across the repo
treecut slice verify_token
treecut slice verify_token refresh_token handle_request

# Walk the call graph: find callers up to 2 hops (default direction=callers)
treecut slice verify_token --depth 2
treecut slice verify_token --depth 2 --direction callers

# Find callees (downstream calls) up to 3 hops
treecut slice verify_token --depth 3 --direction callees

# Expand in both directions (callers + callees) up to 2 hops
treecut slice verify_token --depth 2 --direction both

# Show token-savings telemetry for any slice/map operation
treecut slice verify_token --stats
treecut map --depth 3 --stats
treecut diff-slice --base main --stats

# Extract only functions modified in uncommitted changes + their callers
treecut diff-slice

# Compare against a base branch before opening a PR
treecut diff-slice --base main

# Diff-slice with call-graph traversal and scope filtering
treecut diff-slice --base main --depth 2 --direction both --scope crates/auth
```

### Agentic Terminal Mode (`treecut ask`)

`treecut ask` runs a multi-turn ReAct tool loop using any OpenAI-compatible endpoint (defaults to local **Ollama** at `http://localhost:11434/v1`).

```bash
# Ask architectural questions backed by live AST slicing
treecut ask "trace how session tokens are validated and where they expire"

# Pipe compiler or test errors directly into the agent
cargo test 2>&1 | treecut ask "diagnose this failure using the minimal call chain"

# Use OpenRouter or a custom model
LLM_API_KEY="sk-or-..." treecut ask \
  --base-url "https://openrouter.ai" \
  --model "anthropic/claude-sonnet-4" \
  "review my current git diff for edge cases"
```

---

## Import Alias Resolution

`treecut` v0.2.0 introduces cross-file import alias resolution. When you search for a symbol, `treecut` now tracks local aliases in each file and finds call sites using those aliases:

| Language | Import Syntax | Example |
| :--- | :--- | :--- |
| **Rust** | `use path::symbol as alias;` | `use crate::auth::verify_token as check_tok;` |
| **TypeScript / JavaScript** | `import { symbol as alias } from '...'` | `import { verifyToken as checkTok } from './auth';` |
| **Python** | `from module import symbol as alias` | `from auth import verify_token as check_tok` |
| **Go** | `import alias "pkg/path"` | `import check_tok "github.com/user/auth"` |
| **C#** | `using Alias = Namespace.Symbol;` | `using CheckTok = Auth.VerifyToken;` |

Aliased call sites are clearly annotated in slice outputs:
```text
--- src/middleware.rs:4-4 (via alias check_tok) ---
   2:
   3: pub fn handle_request(token: &str) -> bool {
   4:     check_tok(token)
   5: }
```

---

## Transitive Call-Graph Traversal (v0.4.0)

`treecut` v0.4.0 introduces multi-hop call-graph traversal. Starting from any seed symbol, you can walk up to **4 hops** in either direction:

| Direction | Behavior | Use Case |
| :--- | :--- | :--- |
| `callers` (default) | Find functions that call the target | Impact analysis, "who uses this?" |
| `callees` | Find functions the target calls | Understanding dependencies, "what does this do?" |
| `both` | Expand in both directions | Full feature trace, architecture review |

Output is grouped by hop level for readability:
```text
=== [Hop 0] ===
--- src/auth.rs:1-10 (hop 0) ---
   1: pub fn verify_token(token: &str) -> bool { ... }

=== [Hop 1] ===
--- src/middleware.rs:4-4 (hop 1) ---
   3: pub fn handle_request(token: &str) -> bool {
   4:     check_tok(token)      // calls verify_token via alias

=== [Hop 2] ===
--- src/server.rs:12-12 (hop 2) ---
  11: pub fn handle_connection(req: Request) {
  12:     handle_request(req.token)  // calls handle_request
```

Recursive functions and cycles are handled safely via a visited-set.

---

## Monorepo Workspace & Glob Filtering (v0.4.0)

In large workspaces, restrict slicing to a single crate or package while sharing the root `.treecut/cache.db`:

```bash
# Only slice within crates/auth (relative to repo root)
treecut slice verify_token --scope crates/auth

# Exclude test files using glob patterns
treecut slice verify_token --include "*_test.rs" --include "*.spec.ts"
```

The `--scope` path is resolved relative to `--path` (or current directory). The `--include` patterns use `globset` syntax and act as **exclude** filters (matching files are skipped).

---

## Architecture

`treecut` is structured around a pure, UI-agnostic Rust core shared identically by both interface layers:

```text
                 ┌──────────────────────────┐
                 │     treecut (Binary)     │
                 └────────────┬─────────────┘
                              │
               ┌──────────────┴──────────────┐
               ▼                             ▼
   ┌───────────────────────┐     ┌───────────────────────┐
   │   MCP Server (rmcp)   │     │  Agentic CLI (clap)   │
   │  JSON-RPC over stdio  │     │ ReAct Loop & Pipes    │
   └───────────┬───────────┘     └───────────┬───────────┘
               └──────────────┬──────────────┘
                              ▼
┌──────────────────────────────────────────────────────────┐
│                     Pure Core Engine                     │
│  • ignore Walker      • Tree-sitter (12 Languages)       │
│  • git2 Diff Mapper   • SQLite mtime Cache (.treecut/)   │
└──────────────────────────────────────────────────────────┘
```

* **Zero `stdout` Pollution**: All diagnostics and `tracing` logs route strictly to `stderr`, guaranteeing clean JSON-RPC framing in MCP mode.
* **Automatic Cache Hygiene**: Creates `.treecut/cache.db` alongside a local `.treecut/.gitignore` (`*`) so your working tree stays clean.

---

## Contributing

Contributions are welcome,especially new `tree-sitter` language queries, benchmark suites, and edge-case fixtures.

See [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, validation expectations, and PR guidance. For CI and local validation details, see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

```bash
# Core validation
cargo test --locked
cargo check --locked --no-default-features --features mcp
cargo clippy --all-targets --all-features
cargo fmt --check
```

## Privacy

`treecut` is local-first and does not collect telemetry. See [PRIVACY.md](PRIVACY.md) for details.

## License

Community edition: MIT License. Copyright (c) 2026 Arcvanti. See [LICENSE](LICENSE).

The bundled `arcvanti-license-sdk` is proprietary and licensed under its own terms; see [NOTICE](NOTICE).

## Commercial License

Evaluate locally under the MIT license. For supported/production use with license enforcement, get a [Treecut license](https://arcvanti-devtools.fly.dev/catalog/treecut.html) — or get the [Bundle](https://arcvanti-devtools.fly.dev/catalog/) for all tools.

Evaluate locally. For supported/production use, get a [Treecut license](https://arcvanti-devtools.fly.dev/catalog/treecut.html) — or get the [Bundle](https://arcvanti-devtools.fly.dev/catalog/) for all tools.

### Activate a license

```bash
export DEVTOOLS_LICENSE_KEY="your-license-key"
export DEVTOOLS_ENFORCE=1
treecut --help
```

License validation is opt-in. When `DEVTOOLS_ENFORCE=1`, `treecut` validates the key once at startup against the Arcvanti license server (`LICENSE_SERVER` overrides the default). When unset, no license check runs.
