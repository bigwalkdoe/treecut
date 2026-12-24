use crate::core;
use serde_json::{Value, json};
use std::io::{BufRead, Write};

pub async fn run() {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => {
                let resp = json!({"jsonrpc":"2.0","id":Value::Null,"error":{"code":-32700,"message":"parse error"}});
                let _ = writeln!(stdout, "{}", resp);
                let _ = stdout.flush();
                continue;
            }
        };
        // Validate basic envelope
        let has_id = req.get("id").is_some();
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        // Notifications have no id: never respond.
        if !has_id {
            continue;
        }
        if req.get("jsonrpc").and_then(|v| v.as_str()) != Some("2.0") || method.is_empty() {
            let resp = json!({"jsonrpc":"2.0","id":id,"error":{"code":-32600,"message":"invalid request"}});
            let _ = writeln!(stdout, "{}", resp);
            let _ = stdout.flush();
            continue;
        }
        let resp = if method == "initialize" {
            json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"treecut","version":env!("CARGO_PKG_VERSION")}}})
        } else if method == "ping" {
            json!({"jsonrpc":"2.0","id":id,"result":{}})
        } else if method == "tools/list" {
            json!({"jsonrpc":"2.0","id":id,"result":{"tools":[
                {"name":"repo_skeleton","description":"Generate a compressed repository skeleton with function bodies stripped out.","inputSchema":{"type":"object","properties":{"root":{"type":"string","description":"Repository root (defaults to cwd)"},"max_depth":{"type":"integer","description":"Max directory depth"},"max_chars":{"type":"integer","description":"Max output characters"},"no_cache":{"type":"boolean","description":"Disable SQLite mtime cache"},"stats":{"type":"boolean","description":"Include token-savings stats"},"scope":{"type":"string","description":"Sub-directory scope relative to root"},"include":{"type":"array","items":{"type":"string"},"description":"Glob patterns to exclude (alias: exclude)"},"exclude":{"type":"array","items":{"type":"string"},"description":"Alias for include (glob patterns to exclude)"}}},"annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false}},
                {"name":"slice_symbol","description":"Extract a symbol definition and cross-file call sites/call graph context.","inputSchema":{"type":"object","required":["symbol"],"properties":{"symbol":{"type":"string","description":"Symbol name to slice"},"root":{"type":"string"},"context_lines":{"type":"integer"},"max_chars":{"type":"integer"},"no_cache":{"type":"boolean","description":"Disable SQLite parse cache"},"stats":{"type":"boolean"},"depth":{"type":"integer","description":"Traversal depth 1-4"},"direction":{"type":"string","enum":["callers","callees","both"]},"scope":{"type":"string"},"include":{"type":"array","items":{"type":"string"},"description":"Glob patterns to exclude (alias: exclude)"},"exclude":{"type":"array","items":{"type":"string"},"description":"Alias for include (glob patterns to exclude)"}}},"annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false}},
                {"name":"slice_symbols","description":"Slice multiple symbols in one call with deduplicated overlapping context.","inputSchema":{"type":"object","required":["symbols"],"properties":{"symbols":{"type":"array","items":{"type":"string"}},"root":{"type":"string"},"context_lines":{"type":"integer"},"max_chars":{"type":"integer"},"no_cache":{"type":"boolean","description":"Disable SQLite parse cache"},"stats":{"type":"boolean"},"depth":{"type":"integer"},"direction":{"type":"string","enum":["callers","callees","both"]},"scope":{"type":"string"},"include":{"type":"array","items":{"type":"string"},"description":"Glob patterns to exclude (alias: exclude)"},"exclude":{"type":"array","items":{"type":"string"},"description":"Alias for include (glob patterns to exclude)"}}},"annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false}},
                {"name":"slice_changed_symbols","description":"Slice symbols changed in git diff and optionally include callers.","inputSchema":{"type":"object","properties":{"root":{"type":"string"},"base_ref":{"type":"string","description":"Git base ref to diff against"},"include_callers":{"type":"boolean"},"max_chars":{"type":"integer"},"stats":{"type":"boolean"},"depth":{"type":"integer"},"direction":{"type":"string","enum":["callers","callees","both"]},"scope":{"type":"string"},"include":{"type":"array","items":{"type":"string"},"description":"Glob patterns to exclude (alias: exclude)"},"exclude":{"type":"array","items":{"type":"string"},"description":"Alias for include (glob patterns to exclude)"}}},"annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false}},
                {"name":"read_node","description":"Read a precise line range from a file within an authorized workspace root.","inputSchema":{"type":"object","required":["path","start_line","end_line"],"properties":{"path":{"type":"string"},"start_line":{"type":"integer"},"end_line":{"type":"integer"},"root":{"type":"string","description":"Authorized workspace root (defaults to cwd). Reads outside this root are rejected."}}},"annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false}}
            ]}})
        } else if method == "tools/call" {
            let tool_name = req
                .get("params")
                .and_then(|p| p.get("name"))
                .and_then(|n| n.as_str())
                .unwrap_or("");
            let args = req
                .get("params")
                .and_then(|p| p.get("arguments"))
                .cloned()
                .unwrap_or(json!({}));
            let (text, stats_json, is_error) = match tool_name {
                "repo_skeleton" => {
                    let a = core::RepoSkeletonArgs {
                        root: args
                            .get("root")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        max_depth: args
                            .get("max_depth")
                            .and_then(|v| v.as_u64())
                            .map(|n| n as usize),
                        max_chars: args
                            .get("max_chars")
                            .and_then(|v| v.as_u64())
                            .map(|n| n as usize),
                        no_cache: args.get("no_cache").and_then(|v| v.as_bool()),
                        stats: args.get("stats").and_then(|v| v.as_bool()),
                        scope: args
                            .get("scope")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        include: args
                            .get("include")
                            .or_else(|| args.get("exclude"))
                            .and_then(|v| v.as_array())
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|v| v.as_str())
                                    .map(|s| s.to_string())
                                    .collect()
                            }),
                    };
                    match core::repo_skeleton(&a) {
                        Ok(r) => {
                            let (t, s) = format_tool_output(r);
                            (t, s, false)
                        }
                        Err(e) => (e.to_string(), None, true),
                    }
                }
                "slice_symbol" => {
                    let sym = args.get("symbol").and_then(|v| v.as_str()).unwrap_or("");
                    if sym.is_empty() {
                        ("missing required argument: symbol".to_string(), None, true)
                    } else {
                        let a = core::SliceSymbolArgs {
                            root: args
                                .get("root")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string()),
                            symbol: sym.to_string(),
                            context_lines: args
                                .get("context_lines")
                                .and_then(|v| v.as_u64())
                                .map(|n| n as usize),
                            max_chars: args
                                .get("max_chars")
                                .and_then(|v| v.as_u64())
                                .map(|n| n as usize),
                            no_cache: args.get("no_cache").and_then(|v| v.as_bool()),
                            stats: args.get("stats").and_then(|v| v.as_bool()),
                            depth: args
                                .get("depth")
                                .and_then(|v| v.as_u64())
                                .map(|n| n as usize),
                            direction: args.get("direction").and_then(|v| v.as_str()).and_then(
                                |s| match s.to_lowercase().as_str() {
                                    "callers" => Some(core::models::TraversalDirection::Callers),
                                    "callees" => Some(core::models::TraversalDirection::Callees),
                                    "both" => Some(core::models::TraversalDirection::Both),
                                    _ => None,
                                },
                            ),
                            scope: args
                                .get("scope")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string()),
                            include: args
                                .get("include")
                                .or_else(|| args.get("exclude"))
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter()
                                        .filter_map(|v| v.as_str())
                                        .map(|s| s.to_string())
                                        .collect()
                                }),
                        };
                        match core::slice_symbol(&a) {
                            Ok(r) => {
                                let (t, s) = format_tool_output(r);
                                (t, s, false)
                            }
                            Err(e) => (e.to_string(), None, true),
                        }
                    }
                }
                "slice_symbols" => {
                    let symbols: Vec<String> = args
                        .get("symbols")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str())
                                .map(|s| s.to_string())
                                .collect()
                        })
                        .unwrap_or_default();
                    if symbols.is_empty() {
                        ("missing required argument: symbols".to_string(), None, true)
                    } else {
                        let a = core::SliceSymbolsArgs {
                            root: args
                                .get("root")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string()),
                            symbols,
                            context_lines: args
                                .get("context_lines")
                                .and_then(|v| v.as_u64())
                                .map(|n| n as usize),
                            max_chars: args
                                .get("max_chars")
                                .and_then(|v| v.as_u64())
                                .map(|n| n as usize),
                            no_cache: args.get("no_cache").and_then(|v| v.as_bool()),
                            stats: args.get("stats").and_then(|v| v.as_bool()),
                            depth: args
                                .get("depth")
                                .and_then(|v| v.as_u64())
                                .map(|n| n as usize),
                            direction: args.get("direction").and_then(|v| v.as_str()).and_then(
                                |s| match s.to_lowercase().as_str() {
                                    "callers" => Some(core::models::TraversalDirection::Callers),
                                    "callees" => Some(core::models::TraversalDirection::Callees),
                                    "both" => Some(core::models::TraversalDirection::Both),
                                    _ => None,
                                },
                            ),
                            scope: args
                                .get("scope")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string()),
                            include: args
                                .get("include")
                                .or_else(|| args.get("exclude"))
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter()
                                        .filter_map(|v| v.as_str())
                                        .map(|s| s.to_string())
                                        .collect()
                                }),
                        };
                        match core::slice_symbols(&a) {
                            Ok(r) => {
                                let (t, s) = format_tool_output(r);
                                (t, s, false)
                            }
                            Err(e) => (e.to_string(), None, true),
                        }
                    }
                }
                "slice_changed_symbols" => {
                    let a = core::SliceChangedArgs {
                        root: args
                            .get("root")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        base_ref: args
                            .get("base_ref")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        include_callers: args.get("include_callers").and_then(|v| v.as_bool()),
                        max_chars: args
                            .get("max_chars")
                            .and_then(|v| v.as_u64())
                            .map(|n| n as usize),
                        stats: args.get("stats").and_then(|v| v.as_bool()),
                        depth: args
                            .get("depth")
                            .and_then(|v| v.as_u64())
                            .map(|n| n as usize),
                        direction: args
                            .get("direction")
                            .and_then(|v| v.as_str())
                            .and_then(|s| match s.to_lowercase().as_str() {
                                "callers" => Some(core::models::TraversalDirection::Callers),
                                "callees" => Some(core::models::TraversalDirection::Callees),
                                "both" => Some(core::models::TraversalDirection::Both),
                                _ => None,
                            }),
                        scope: args
                            .get("scope")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        include: args
                            .get("include")
                            .or_else(|| args.get("exclude"))
                            .and_then(|v| v.as_array())
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|v| v.as_str())
                                    .map(|s| s.to_string())
                                    .collect()
                            }),
                    };
                    match core::slice_changed_symbols(&a) {
                        Ok(r) => {
                            let (t, s) = format_tool_output(r);
                            (t, s, false)
                        }
                        Err(e) => (e.to_string(), None, true),
                    }
                }
                "read_node" => {
                    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                    let start_line = args.get("start_line").and_then(|v| v.as_u64());
                    let end_line = args.get("end_line").and_then(|v| v.as_u64());
                    let root = args
                        .get("root")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    if path.is_empty() {
                        ("missing required argument: path".to_string(), None, true)
                    } else if let Some(start_line) = start_line {
                        if let Some(end_line) = end_line {
                            let a = core::ReadNodeArgs {
                                path: path.to_string(),
                                start_line: start_line as usize,
                                end_line: end_line as usize,
                                root,
                            };
                            match core::read_node(&a) {
                                Ok(r) => {
                                    let (t, s) = format_tool_output(r);
                                    (t, s, false)
                                }
                                Err(e) => (e.to_string(), None, true),
                            }
                        } else {
                            (
                                "missing required argument: end_line".to_string(),
                                None,
                                true,
                            )
                        }
                    } else {
                        (
                            "missing required argument: start_line".to_string(),
                            None,
                            true,
                        )
                    }
                }
                _ => (format!("unknown tool: {tool_name}"), None, true),
            };
            let mut content = vec![json!({"type":"text","text":text})];
            if let Some(stats) = stats_json {
                content.push(json!({"type":"text","text":stats.to_string()}));
            }
            json!({"jsonrpc":"2.0","id":id,"result":{"content":content,"isError":is_error}})
        } else {
            json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"method not found"}})
        };
        let _ = writeln!(stdout, "{}", resp);
        let _ = stdout.flush();
    }
}

fn format_tool_output(out: core::ToolOutput) -> (String, Option<Value>) {
    match out.stats {
        Some(stats) => {
            let stats_json = json!({
                "files_scanned": stats.files_scanned,
                "files_matched": stats.files_matched,
                "full_files_bytes": stats.full_files_bytes,
                "sliced_bytes": stats.sliced_bytes,
                "estimated_tokens_saved": stats.estimated_tokens_saved,
                "reduction_percent": stats.reduction_percent
            });
            let text = format!(
                "{}\n\n=== Slice Statistics ===\nFiles scanned:       {}\nFiles matched:       {}\nFull files (bytes):  {}\nSliced output (bytes): {}\nEst. tokens saved:   {}\nReduction:           {:.1}%",
                out.text,
                stats.files_scanned,
                stats.files_matched,
                stats.full_files_bytes,
                stats.sliced_bytes,
                stats.estimated_tokens_saved,
                stats.reduction_percent
            );
            (text, Some(stats_json))
        }
        None => (out.text, None),
    }
}
