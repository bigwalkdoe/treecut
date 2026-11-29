# Launch Post: The *cut Suite
**Format:** Combined launch post — logcut + treecut
**Platforms:** Hacker News (Show HN), r/rust, r/LocalLLaMA, X

---

## Show HN (primary post)

**Title:** Show HN: The \*cut Suite – local-first context slicing for AI coding agents

**Body:**

AI coding agents debug badly for one of two reasons: they grep blindly, or they read entire files just to trace one function.

We built two local-first Rust tools to fix both halves of the loop — together, covering crash → root cause → fix without ever leaving the machine.

**`logcut`** is the runtime half. Watch a command (`logcut watch -- cargo run`), slice failing tests, slice logs/NDJSON with trace breadcrumbs, slice compiler output into root causes with `file:line` snippets, redact secrets. It pinpoints the exact crash.

**`treecut`** is the static half. Feed it a symbol — `treecut slice verify_token --depth 2 --direction both` — and it walks the call graph (upstream/downstream, across 12 languages with alias resolution) to return the surgical definition + callers + callees.

**The loop:**

```bash
cargo build 2>&1 | logcut build
treecut slice verify_token --depth 2 --direction both
```

Wire either as an MCP server into OpenCode, Claude Code, or Cursor and let the agent close the loop.

Local-first throughout: SQLite mtime cache, zero daemons, no API keys, no hosted calls.

```bash
cargo install logcut && cargo install treecut
```

---

## r/rust

**Title:** Show r/rust: two local-first Rust tools for AI agent debugging — `logcut` + `treecut`

**Body:**

Every AI coding agent debugging session in a Rust repo starts the same way: grep, or dump the file, hoping the agent finds the right function before it burns context.

We made two crates to fix that:

- **`logcut`** — runtime slicing: watch, slice logs/tests/compiler output, correlate NDJSON trace breadcrumbs, pinpoint `file:line`. The runtime evidence half.
- **`treecut`** — static slicing: `slice_symbol` with `--depth`/`--direction`, alias resolution across 12 languages, call-graph blast radius. The static context half.

Stacked: crash → pinpoint → blast radius → fix, locally.

```bash
cargo install logcut && cargo install treecut
```

Feedback welcome — especially on the alias-annotated call sites.

---

## r/LocalLLaMA

**Title:** Local-first AI agent debugging: from crash to fix with `treecut` + `logcut`

**Body:**

For local-LLM folks: the full debugging loop without a single hosted call.

- `logcut watch -- <cmd>` catches live crashes and saves the last-crash report with breadcrumbs.
- `logcut slice/test/build` trim logs, tests, compiler noise down to the surgical `file:line`.
- `treecut slice <symbol> --depth 2 --direction both` maps the call graph so the agent knows the blast radius before writing the fix.

Then point your local model (Ollama) at the MCP servers. No tokens burned on full-file dumps. No cloud. No daemons.

---

## X

**Thread:**

1/ AI agents debug badly: grep blindly, or dump entire files just to trace one function.

2/ So we built two local-first Rust tools. Together: the full crash → fix loop.

3/ `logcut` watches crashing commands, slices logs/tests/compiler errors, pinpoints file:line.

4/ `treecut` slices a symbol into its full call-graph blast radius, alias-aware, 12 languages.

5/ Loop: logcut finds the crash. treecut maps the fix surface. Agent ships the fix.

6/ Local-first. Zero daemons. No API keys. No token burn.

```bash
cargo install logcut && cargo install treecut
```

---

## Numbers (fill from cut-bench spike)

Do not publish this section until the cut-bench spike has measured numbers. Every cell must come from a run, not an estimate.

| Task | Input tokens (without / with tools) | Tool-call round trips (without / with tools) |
| --- | --- | --- |
| TBD | TBD | TBD |
