# Privacy Policy

`treecut` is a local-first CLI and MCP stdio server for AST/call-graph context slicing.

## Data Processing

- **Local processing:** `treecut` reads source files, repository metadata, and git diff information from the local filesystem/workspace you point it at.
- **No telemetry:** `treecut` does not collect or transmit analytics/telemetry.
- **No hosted service:** The MCP server runs locally over stdio and does not operate a remote backend.

## Network Use

- **Default MCP/CLI slicing commands:** `repo_skeleton`, `slice_symbol`, `slice_symbols`, `slice_changed_symbols`, `read_node`, `map`, `slice`, and `diff-slice` operate on local data and do not send repository contents to third-party services.
- **Optional `ask` command:** If you use `treecut ask`, prompts and tool-selected context may be sent to the configured OpenAI-compatible LLM endpoint (local or remote, depending on your `TREECT_BASE_URL` / `--base-url` and API key configuration). This is user-initiated.

## Data Retention

- `treecut` may create a local cache at `.treecut/cache.db` inside the target repository/workspace to speed up repeated slices. You can disable cache use with `--no-cache`/`no_cache` where supported and delete `.treecut/` at any time.

## Contact

For privacy questions or concerns, open an issue at https://github.com/bigwalkdoe/treecut/issues.
