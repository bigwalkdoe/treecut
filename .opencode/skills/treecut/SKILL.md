---
name: treecut
description: Map and slice a codebase by AST instead of reading whole files - get a compressed repo skeleton, a symbol's definition plus cross-file callers/callees, or the blast radius of a git diff, via the treecut CLI or its MCP tools (repo_skeleton, slice_symbol, slice_symbols, slice_changed_symbols, read_node). Use when you need to locate or understand code, trace who calls what, or review uncommitted changes in a repo of any size.
---

# treecut

Local-first AST, call-graph and git-diff context slicing for AI coding agents. Two ways in:

- **CLI** (any shell): `treecut <map|slice|diff-slice|ask>`
- **MCP** (`stdio` server): `treecut mcp` exposes five tools

## When to use it

- You need to find where a symbol is defined and who calls it, without grepping blindly.
- You want a compressed map of a repo or subdirectory before reading anything.
- You are reviewing a diff and need the changed symbols plus impacted callers.
- Pair with `logcut`: logcut explains what broke at runtime, treecut maps the code paths to change.

Don't use it for slicing runtime logs or compiler output - that is logcut's job.

## Quick start

```bash
cargo install treecut                 # or: brew install bigwalkdoe/tap/treecut
treecut init --all                    # wires MCP config + /slice command for OpenCode, Claude Code, Cursor
treecut map --depth 3 --stats          # repo skeleton, token savings on stderr
```

- 12 languages, zero config: Rust, Python, TypeScript/TSX, Go, Java, C/C++, JavaScript/JSX, C#, Ruby, PHP, Swift, Bash.
- Cache: `.treecut/cache.db` is created automatically (with a local `.treecut/.gitignore`), keyed by mtime/size + content hash.

## The optimal loop

1. **Map first** - `treecut map [--scope crates/auth] [--depth 3]` to see the shape of the repo cheaply.
2. **Slice the symbol** - `treecut slice <symbol>` returns its definition plus cross-file call sites (aliased imports annotated).
3. **Walk the graph only as far as needed** - add `--depth 2 --direction callers|callees|both` (max 4 hops; cycles handled).
4. **Diff before a PR** - `treecut diff-slice --base main` intersects git hunks with AST spans and returns changed symbols + their callers.
5. **Read precisely** - once you know the node, `read_node` (MCP) or the file tool reads only the exact line range.

## Rules of thumb

- Prefer `slice` over reading whole files: it dedupes overlapping context and keeps only the definition + callers.
- `--include <glob>` is an **exclude** filter (matching files are skipped), despite the name.
- `--scope` is resolved relative to `--path` (or the current directory) and shares the root cache.
- `--stats` goes to stderr, so stdout stays pipe-safe.
- `--depth` is capped at 4; the default direction is `callers`.
- In MCP mode stdout is JSON-RPC only - never wrap `treecut mcp` in something that prints banners.

## Command map

| Goal | CLI | MCP tool |
|---|---|---|
| Compressed repo map | `treecut map [--depth 3] [--max-chars 12000]` | `repo_skeleton` |
| One symbol + callers | `treecut slice <symbol>` | `slice_symbol` |
| Several symbols at once | `treecut slice <sym1> <sym2>` | `slice_symbols` |
| Changed symbols in a diff | `treecut diff-slice [--base main]` | `slice_changed_symbols` |
| Exact line range | file tools | `read_node` |
| Wire agents | `treecut init --all` | - |
| Agentic Q&A | `treecut ask "<question>"` | - |

## Troubleshooting

- **`--include` excludes instead of including** - by design; it is an exclude filter. Drop the flag to keep the files.
- **Slices look scoped oddly** - `--scope` is relative to `--path`; pass an explicit `--path` when not at the repo root.
- **Stale or wrong results** - the cache validates by mtime/size and content hash; delete `.treecut/cache.db` to force a clean parse.
- **`treecut ask` cannot reach a model** - it defaults to local Ollama at `http://localhost:11434/v1`; pass `--base-url` and `--model` (plus `LLM_API_KEY` for hosted endpoints) otherwise.
- **`treecut mcp` produces no JSON-RPC** - binary built without the `mcp` feature, or stdout polluted by a wrapper.

## For other agents

- **OpenCode / Claude Code / Cursor**: `treecut init --all` writes the MCP config and the `/slice` slash command for each; rerunning is safe.
- **Generic**: configure a stdio server with command `treecut`, args `["mcp"]`.
