use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

struct McpProc {
    child: std::process::Child,
    reader: BufReader<std::process::ChildStdout>,
}

impl McpProc {
    fn spawn() -> Self {
        let bin = env!("CARGO_BIN_EXE_treecut");
        let mut child = Command::new(bin)
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn treecut mcp");
        let stdout = child.stdout.take().expect("stdout");
        Self {
            child,
            reader: BufReader::new(stdout),
        }
    }

    fn send(&mut self, msg: &serde_json::Value) {
        let stdin = self.child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "{}", msg).expect("write");
        stdin.flush().expect("flush");
    }

    fn send_raw(&mut self, line: &str) {
        let stdin = self.child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "{}", line).expect("write");
        stdin.flush().expect("flush");
    }

    fn read_line(&mut self) -> serde_json::Value {
        let mut line = String::new();
        let n = self.reader.read_line(&mut line).expect("read line");
        assert!(n > 0, "unexpected EOF: {line}");
        serde_json::from_str(line.trim()).expect("json response")
    }
}

impl Drop for McpProc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn ping_returns_empty_result_with_matching_id() {
    let mut mcp = McpProc::spawn();
    mcp.send(&serde_json::json!({"jsonrpc":"2.0","id":7,"method":"ping"}));
    let resp = mcp.read_line();
    assert_eq!(resp["jsonrpc"], "2.0");
    assert_eq!(resp["id"], 7);
    assert_eq!(resp["result"], serde_json::json!({}));
    assert!(resp.get("error").is_none());
}

#[test]
fn notification_produces_no_response() {
    let mut mcp = McpProc::spawn();
    // Notification (no id) must not produce a response.
    mcp.send(&serde_json::json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    // Unknown notification also must not produce a response.
    mcp.send(&serde_json::json!({"jsonrpc":"2.0","method":"notifications/something_else"}));
    // Follow with a real request; only this should produce output.
    mcp.send(&serde_json::json!({"jsonrpc":"2.0","id":1,"method":"ping"}));
    let resp = mcp.read_line();
    assert_eq!(resp["id"], 1);
    assert_eq!(resp["result"], serde_json::json!({}));
}

#[test]
fn malformed_json_returns_parse_error() {
    let mut mcp = McpProc::spawn();
    mcp.send_raw("{not json");
    let resp = mcp.read_line();
    assert_eq!(resp["jsonrpc"], "2.0");
    assert_eq!(resp["id"], serde_json::Value::Null);
    assert_eq!(resp["error"]["code"], -32700);
}

#[test]
fn invalid_request_envelope_returns_error() {
    let mut mcp = McpProc::spawn();
    // Missing jsonrpc version.
    mcp.send(&serde_json::json!({"id":2,"method":"ping"}));
    let resp = mcp.read_line();
    assert_eq!(resp["id"], 2);
    assert_eq!(resp["error"]["code"], -32600);
}

#[test]
fn initialize_and_tools_list_remain_compatible() {
    let mut mcp = McpProc::spawn();
    mcp.send(&serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}));
    let init = mcp.read_line();
    assert_eq!(init["id"], 1);
    assert_eq!(init["result"]["serverInfo"]["name"], "treecut");
    assert!(init["result"]["capabilities"]["tools"].is_object());

    mcp.send(&serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}));
    let list = mcp.read_line();
    let tools = list["result"]["tools"].as_array().expect("tools array");
    assert!(tools.iter().any(|t| t["name"] == "repo_skeleton"));
    assert!(tools.iter().any(|t| t["name"] == "read_node"));
}
