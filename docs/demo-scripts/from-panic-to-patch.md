# Demo Script: From Panic to Patch
**Format:** Live terminal + voiceover · **Runtime:** ~3 minutes
**Tools:** `logcut` (runtime slicing) + `treecut` (static slicing)

## Prerequisites
- Both binaries installed: `cargo install logcut && cargo install treecut`
- Demo app: Rust service where `verify_token` (in `src/auth.rs`) is called via an alias (`check_tok`) from `handle_request` (in `src/middleware.rs`), which is called from `handle_connection` (in `src/server.rs).

## Scene 1 — The Crash (0:00–0:20)
**Terminal 1:**
```bash
cargo run 2>&1 | logcut watch --workspace-root ./demo-app
```

**Narration:** "Something crashed. The full log is noisy — thousands of lines. We pipe through logcut."

**Expected:** `logcut watch` tails the stream and atomically writes the last crash to `.logcut/last-crash.md`.

## Scene 2 — Pinpoint the Crash (0:20–0:40)
**Show `.logcut/last-crash.md`:**
```markdown
## Last Crash
- Panic: index out of bounds: the len is 64 but the index is 128
- Location: src/auth.rs:42 — verify_token
- Trace breadcrumbs: GET /login → handle_request → verify_token (via alias check_tok)
```

**Narration:** "Runtime half of the suite did its job — exact crashing file:line, with trace breadcrumbs."

## Scene 3 — Expand to the Blast Radius (0:40–1:20)
**Terminal 2:**
```bash
treecut slice verify_token --depth 2 --direction both --stats
```

**Expected:** Hop-grouped output — `[Hop 0]` the definition, `[Hop 1]` callers, `[Hop 2]` callers of callers, with aliased call sites annotated `(via alias check_tok)`.

**Narration:** "Static half of the suite takes that symbol and maps the full fix surface."

## Scene 4 — Agent Fixes It (1:20–2:30)
- OpenCode / Claude Code / Cursor with both MCP servers enabled.
- Agent consumes: logcut's crash context (`last-crash.md` / `slice_log`) + treecut's call-graph slice (`slice_symbol`).
- Agent writes the fix, validates with:
  ```bash
  cargo test 2>&1 | logcut test --stats
  ```

## Scene 5 — Resolution & Loop Close (2:30–3:00)
- `logcut watch` shows the run going clean; tests pass through `logcut test`.
- Optional loop-back: new crash → new slice → new fix.

**Closing line:** "From panic to patched — the entire debugging loop, locally, with two Rust binaries."

## Delivery Notes
- Cut S1 from the raw panic, lead with the fix complexity; use S2/S3 as the money shots.
- Keep the `--stats` telemetry callouts — they sell the token-savings story visually.
