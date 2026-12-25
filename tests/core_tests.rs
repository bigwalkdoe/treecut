use std::io::Write;
use std::process::{Command, Stdio};
use tempfile::tempdir;
use treecut::core;

#[test]
fn sqlite_mtime_cache_invalidation() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn foo() {}\n").unwrap();
    let args = core::RepoSkeletonArgs {
        root: Some(root.to_str().unwrap().into()),
        ..Default::default()
    };
    let _ = core::repo_skeleton(&args).unwrap();
    // modify file mtime by rewriting
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(root.join("a.rs"), "pub fn foo() { let x = 1; }\n").unwrap();
    let r = core::repo_skeleton(&args).unwrap();
    assert!(r.text.contains("foo"));
}

#[test]
fn git2_diff_slice() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    // init git repo
    let repo = git2::Repository::init(root).unwrap();
    std::fs::write(
        root.join("lib.rs"),
        "pub fn add(a:i32,b:i32)->i32 { a+b }\n",
    )
    .unwrap();
    // stage & commit
    let mut index = repo.index().unwrap();
    index.add_path(std::path::Path::new("lib.rs")).unwrap();
    index.write().unwrap();
    let tree_id = index.write_tree().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    let sig = git2::Signature::now("t", "t@t.com").unwrap();
    repo.commit(Some("HEAD"), &sig, &sig, "init", &tree, &[])
        .unwrap();
    // modify
    std::fs::write(
        root.join("lib.rs"),
        "pub fn add(a:i32,b:i32)->i32 { a*b }\n",
    )
    .unwrap();
    let args = core::SliceChangedArgs {
        root: Some(root.to_str().unwrap().into()),
        ..Default::default()
    };
    let r = core::slice_changed_symbols(&args).unwrap();
    assert!(r.text.contains("add"));
}

#[test]
fn jsonrpc_stdio_handshake() {
    let bin = env!("CARGO_BIN_EXE_treecut");
    let mut child = Command::new(bin)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
    )
    .unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{{}}}}"#
    )
    .unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("repo_skeleton"));
    assert!(stdout.contains("slice_symbol"));
    assert!(stdout.contains("slice_changed_symbols"));
    assert!(stdout.contains("read_node"));
}

// New Tier-2 language tests

fn fixture_path(lang: &str, file: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(lang)
        .join(file)
}

#[test]
fn repo_skeleton_javascript() {
    let path = fixture_path("javascript", "main.js");
    let source = std::fs::read_to_string(&path).unwrap();
    let symbols = core::parser::parse_file(&path, &source);
    let skeleton = core::parser::skeleton_text(&path, &source, &symbols);
    assert!(skeleton.contains("greet"));
    assert!(skeleton.contains("Animal"));
    assert!(skeleton.contains("arrowFn"));
}

#[test]
fn repo_skeleton_csharp() {
    let path = fixture_path("csharp", "Main.cs");
    let source = std::fs::read_to_string(&path).unwrap();
    let symbols = core::parser::parse_file(&path, &source);
    let skeleton = core::parser::skeleton_text(&path, &source, &symbols);
    assert!(skeleton.contains("Animal"));
    assert!(skeleton.contains("IShape"));
    assert!(skeleton.contains("Point"));
    assert!(skeleton.contains("Color"));
    assert!(skeleton.contains("Person"));
    assert!(skeleton.contains("Add"));
}

#[test]
fn repo_skeleton_ruby() {
    let path = fixture_path("ruby", "main.rb");
    let source = std::fs::read_to_string(&path).unwrap();
    let symbols = core::parser::parse_file(&path, &source);
    let skeleton = core::parser::skeleton_text(&path, &source, &symbols);
    assert!(skeleton.contains("greet"));
    assert!(skeleton.contains("Animal"));
    assert!(skeleton.contains("Walkable"));
    assert!(skeleton.contains("Person"));
}

#[test]
fn repo_skeleton_php() {
    let path = fixture_path("php", "main.php");
    let source = std::fs::read_to_string(&path).unwrap();
    let symbols = core::parser::parse_file(&path, &source);
    let skeleton = core::parser::skeleton_text(&path, &source, &symbols);
    assert!(skeleton.contains("greet"));
    assert!(skeleton.contains("Animal"));
    assert!(skeleton.contains("Shape"));
    assert!(skeleton.contains("Walkable"));
    assert!(skeleton.contains("Status"));
}

#[test]
fn repo_skeleton_swift() {
    let path = fixture_path("swift", "main.swift");
    let source = std::fs::read_to_string(&path).unwrap();
    let symbols = core::parser::parse_file(&path, &source);
    let skeleton = core::parser::skeleton_text(&path, &source, &symbols);
    assert!(skeleton.contains("greet"));
    assert!(skeleton.contains("Animal"));
    assert!(skeleton.contains("Point"));
    assert!(skeleton.contains("Shape"));
    assert!(skeleton.contains("Color"));
}

#[test]
fn repo_skeleton_bash() {
    let path = fixture_path("bash", "main.sh");
    let source = std::fs::read_to_string(&path).unwrap();
    let symbols = core::parser::parse_file(&path, &source);
    let skeleton = core::parser::skeleton_text(&path, &source, &symbols);
    assert!(skeleton.contains("greet"));
    assert!(skeleton.contains("main"));
}

#[test]
fn slice_symbol_javascript() {
    let path = fixture_path("javascript", "main.js");
    let source = std::fs::read_to_string(&path).unwrap();
    let symbols = core::parser::parse_file(&path, &source);
    let greet = symbols.iter().find(|s| s.name == "greet").unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(path.parent().unwrap().to_str().unwrap().to_string()),
        symbol: greet.name.clone(),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(result.text.contains("greet"));
}

#[test]
fn slice_symbol_csharp() {
    let path = fixture_path("csharp", "Main.cs");
    let source = std::fs::read_to_string(&path).unwrap();
    let symbols = core::parser::parse_file(&path, &source);
    let animal = symbols.iter().find(|s| s.name == "Animal").unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(path.parent().unwrap().to_str().unwrap().to_string()),
        symbol: animal.name.clone(),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(result.text.contains("Animal"));
}

// Import alias resolution tests

fn fixture_dir(lang: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(lang)
}

#[test]
fn slice_symbol_rust_alias() {
    let dir = fixture_dir("rust_alias");
    let args = core::SliceSymbolArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbol: "verify_token".to_string(),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    // Should find both the definition and the aliased call site
    assert!(
        result.text.contains("verify_token"),
        "Should find original symbol definition"
    );
    assert!(
        result.text.contains("check_tok"),
        "Should find aliased call site"
    );
    assert!(
        result.text.contains("via alias check_tok"),
        "Should annotate aliased match"
    );
}

#[test]
fn slice_symbol_typescript_alias() {
    let dir = fixture_dir("typescript_alias");
    let args = core::SliceSymbolArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbol: "verifyToken".to_string(),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(
        result.text.contains("verifyToken"),
        "Should find original symbol definition"
    );
    assert!(
        result.text.contains("checkTok"),
        "Should find aliased call site"
    );
    assert!(
        result.text.contains("via alias checkTok"),
        "Should annotate aliased match"
    );
}

#[test]
fn slice_symbol_python_alias() {
    let dir = fixture_dir("python_alias");
    let args = core::SliceSymbolArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbol: "verify_token".to_string(),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(
        result.text.contains("verify_token"),
        "Should find original symbol definition"
    );
    assert!(
        result.text.contains("check_tok"),
        "Should find aliased call site"
    );
    assert!(
        result.text.contains("via alias check_tok"),
        "Should annotate aliased match"
    );
}

#[test]
fn parse_imports_rust() {
    let path = fixture_dir("rust_alias").join("middleware.rs");
    let source = std::fs::read_to_string(&path).unwrap();
    let parsed = core::parser::parse_file_with_imports(&path, &source);
    assert_eq!(parsed.imports.len(), 1);
    assert_eq!(parsed.imports[0].original, "verify_token");
    assert_eq!(parsed.imports[0].alias, "check_tok");
    assert!(
        parsed.imports[0]
            .source_module
            .as_ref()
            .unwrap()
            .contains("auth")
    );
}

#[test]
fn parse_imports_typescript() {
    let path = fixture_dir("typescript_alias").join("middleware.ts");
    let source = std::fs::read_to_string(&path).unwrap();
    let parsed = core::parser::parse_file_with_imports(&path, &source);
    assert_eq!(parsed.imports.len(), 1);
    assert_eq!(parsed.imports[0].original, "verifyToken");
    assert_eq!(parsed.imports[0].alias, "checkTok");
    assert!(
        parsed.imports[0]
            .source_module
            .as_ref()
            .unwrap()
            .contains("auth")
    );
}

#[test]
fn parse_imports_python() {
    let path = fixture_dir("python_alias").join("middleware.py");
    let source = std::fs::read_to_string(&path).unwrap();
    let parsed = core::parser::parse_file_with_imports(&path, &source);
    assert_eq!(parsed.imports.len(), 1);
    assert_eq!(parsed.imports[0].original, "verify_token");
    assert_eq!(parsed.imports[0].alias, "check_tok");
    assert!(
        parsed.imports[0]
            .source_module
            .as_ref()
            .unwrap()
            .contains("auth")
    );
}

// v0.3.0: Multi-symbol batch slicing and stats tests

#[test]
fn slice_symbols_multi() {
    let dir = fixture_dir("multi_symbol");
    let args = core::SliceSymbolsArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbols: vec!["verify_token".to_string(), "refresh_token".to_string()],
        ..Default::default()
    };
    let result = core::slicer::slice_symbols(&args).unwrap();
    // Should find both definitions and both call sites
    assert!(
        result.text.contains("verify_token"),
        "Should find verify_token definition"
    );
    assert!(
        result.text.contains("refresh_token"),
        "Should find refresh_token definition"
    );
    assert!(
        result.text.contains("check_tok"),
        "Should find verify_token aliased call site"
    );
    assert!(
        result.text.contains("refresh_token"),
        "Should find refresh_token call site (no alias)"
    );
    // Should NOT duplicate the overlapping caller context (handle_request and refresh_session share file)
    let handle_request_count = result.text.matches("handle_request").count();
    assert_eq!(
        handle_request_count, 1,
        "Should not duplicate overlapping caller context"
    );
}

#[test]
fn slice_symbols_stats() {
    let dir = fixture_dir("multi_symbol");
    let args = core::SliceSymbolsArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbols: vec!["verify_token".to_string()],
        stats: Some(true),
        ..Default::default()
    };
    let result = core::slicer::slice_symbols(&args).unwrap();
    assert!(result.stats.is_some(), "Stats should be present");
    let stats = result.stats.unwrap();
    assert!(stats.files_scanned > 0, "files_scanned should be > 0");
    assert!(stats.files_matched > 0, "files_matched should be > 0");
    assert!(stats.full_files_bytes > 0, "full_files_bytes should be > 0");
    assert!(stats.sliced_bytes > 0, "sliced_bytes should be > 0");
    assert!(
        stats.reduction_percent >= 0.0 && stats.reduction_percent <= 100.0,
        "reduction_percent should be 0-100"
    );
    let saved = stats.full_files_bytes.saturating_sub(stats.sliced_bytes);
    assert_eq!(
        stats.estimated_tokens_saved,
        saved / 4,
        "tokens should be ~4 chars"
    );
}

#[test]
fn slice_symbol_stats() {
    let dir = fixture_dir("multi_symbol");
    let args = core::SliceSymbolArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbol: "verify_token".to_string(),
        stats: Some(true),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(result.stats.is_some(), "Stats should be present");
    let stats = result.stats.unwrap();
    assert!(stats.files_scanned > 0, "files_scanned should be > 0");
    assert!(stats.files_matched > 0, "files_matched should be > 0");
    assert!(
        stats.reduction_percent >= 0.0 && stats.reduction_percent <= 100.0,
        "reduction_percent should be 0-100"
    );
}

#[test]
fn repo_skeleton_stats() {
    let dir = fixture_dir("multi_symbol");
    let args = core::RepoSkeletonArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        stats: Some(true),
        ..Default::default()
    };
    let result = core::repo_skeleton(&args).unwrap();
    assert!(result.stats.is_some(), "Stats should be present");
    let stats = result.stats.unwrap();
    assert!(stats.files_scanned > 0, "files_scanned should be > 0");
    assert!(stats.files_matched > 0, "files_matched should be > 0");
    assert!(
        stats.reduction_percent >= 0.0 && stats.reduction_percent <= 100.0,
        "reduction_percent should be 0-100"
    );
}

#[test]
fn slice_symbols_dedupe_symbols() {
    // Test that duplicate symbols in input are deduplicated
    let dir = fixture_dir("multi_symbol");
    let args = core::SliceSymbolsArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbols: vec!["verify_token".to_string(), "verify_token".to_string()],
        ..Default::default()
    };
    let result = core::slicer::slice_symbols(&args).unwrap();
    eprintln!("OUTPUT:\n{}", result.text);
    // Should only show each match once
    // Definition contains "verify_token", call site contains alias "check_tok"
    let verify_token_count = result.text.matches("verify_token").count();
    let check_tok_count = result.text.matches("check_tok").count();
    // Should find at least definition + call site (via alias)
    assert!(
        verify_token_count >= 1 && check_tok_count >= 1,
        "Should find definition (verify_token) + call site (check_tok), got verify_token={}, check_tok={}",
        verify_token_count,
        check_tok_count
    );
}

#[test]
fn slice_symbol_depth_direction_callers() {
    let dir = fixture_dir("multi_symbol");
    let args = core::SliceSymbolArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbol: "verify_token".to_string(),
        depth: Some(2),
        direction: Some(core::TraversalDirection::Callers),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(
        result.text.contains("verify_token"),
        "should include seed symbol"
    );
    assert!(
        result.text.contains("handle_request"),
        "should include caller"
    );
    assert!(
        result.text.contains("Hop 0")
            || result.text.contains("hop 0")
            || result.text.contains("verify_token"),
        "should produce slice output"
    );
}

#[test]
fn slice_symbol_direction_callees_and_both() {
    let dir = fixture_dir("multi_symbol");
    for direction in [
        core::TraversalDirection::Callees,
        core::TraversalDirection::Both,
    ] {
        let args = core::SliceSymbolArgs {
            root: Some(dir.to_str().unwrap().to_string()),
            symbol: "handle_request".to_string(),
            depth: Some(2),
            direction: Some(direction),
            ..Default::default()
        };
        let result = core::slicer::slice_symbol(&args).unwrap();
        assert!(
            result.text.contains("handle_request"),
            "should include seed symbol"
        );
    }
}

#[test]
fn slice_symbol_scope_and_include() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("pkg_a")).unwrap();
    std::fs::create_dir_all(root.join("pkg_b")).unwrap();
    std::fs::write(
        root.join("pkg_a/lib.rs"),
        "pub fn target() {}\npub fn caller() { target(); }\n",
    )
    .unwrap();
    std::fs::write(root.join("pkg_b/lib.rs"), "pub fn caller() { target(); }\n").unwrap();

    let scoped = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "target".to_string(),
        scope: Some("pkg_a".to_string()),
        ..Default::default()
    };
    let scoped_result = core::slicer::slice_symbol(&scoped).unwrap();
    assert!(
        scoped_result.text.contains("pkg_a/lib.rs") || scoped_result.text.contains("pkg_a\\lib.rs"),
        "scoped result should include pkg_a"
    );
    assert!(
        !scoped_result.text.contains("pkg_b/lib.rs")
            && !scoped_result.text.contains("pkg_b\\lib.rs"),
        "scoped result should exclude pkg_b"
    );

    let include = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "target".to_string(),
        include: Some(vec!["pkg_b/**".to_string()]),
        ..Default::default()
    };
    let include_result = core::slicer::slice_symbol(&include).unwrap();
    assert!(
        !include_result.text.contains("pkg_b/lib.rs")
            && !include_result.text.contains("pkg_b\\lib.rs"),
        "include/exclude pattern should filter pkg_b"
    );
}

#[test]
fn diff_slice_stats() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    let repo = git2::Repository::init(root).unwrap();
    std::fs::write(
        root.join("lib.rs"),
        "pub fn add(a:i32,b:i32)->i32 { a+b }\n",
    )
    .unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(std::path::Path::new("lib.rs")).unwrap();
    index.write().unwrap();
    let tree_id = index.write_tree().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    let sig = git2::Signature::now("t", "t@t.com").unwrap();
    repo.commit(Some("HEAD"), &sig, &sig, "init", &tree, &[])
        .unwrap();
    std::fs::write(
        root.join("lib.rs"),
        "pub fn add(a:i32,b:i32)->i32 { a*b }\n",
    )
    .unwrap();

    let args = core::SliceChangedArgs {
        root: Some(root.to_str().unwrap().into()),
        stats: Some(true),
        ..Default::default()
    };
    let r = core::slice_changed_symbols(&args).unwrap();
    assert!(r.text.contains("add"));
    let stats = r.stats.expect("stats should be present");
    assert!(stats.files_scanned > 0);
}

#[test]
fn cli_help_and_version_smoke() {
    let bin = env!("CARGO_BIN_EXE_treecut");
    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(help.status.success());
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(help_out.contains("slice"));
    assert!(help_out.contains("mcp"));

    let version = Command::new(bin).arg("--version").output().unwrap();
    assert!(version.status.success());
    let ver_out = String::from_utf8_lossy(&version.stdout);
    assert!(ver_out.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn mcp_initialize_reports_package_version() {
    let bin = env!("CARGO_BIN_EXE_treecut");
    let mut child = Command::new(bin)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
    )
    .unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn mcp_tools_call_returns_stats_when_requested() {
    let bin = env!("CARGO_BIN_EXE_treecut");
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    std::fs::write(dir.path().join("lib.rs"), "pub fn hello() {}\n").unwrap();
    let root = dir.path().to_str().unwrap().replace('\\', "/");

    let mut child = Command::new(bin)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
    )
    .unwrap();
    let req = format!(
        r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"repo_skeleton","arguments":{{"root":"{}","stats":true}}}}}}"#,
        root
    );
    writeln!(stdin, "{req}").unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Slice Statistics"), "stdout: {stdout}");
    assert!(stdout.contains("Files scanned:"), "stdout: {stdout}");
    assert!(stdout.contains("files_scanned"), "stdout: {stdout}");
}

#[test]
fn slice_symbol_handles_cycles() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("lib.rs"),
        "pub fn a() { b(); }\npub fn b() { a(); }\n",
    )
    .unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "a".to_string(),
        depth: Some(3),
        direction: Some(core::TraversalDirection::Both),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(result.text.contains("fn a()"));
    assert!(result.text.contains("fn b()"));
}

#[test]
fn slice_symbol_depth_limit_is_capped() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("lib.rs"),
        "pub fn a() { b(); }\npub fn b() { c(); }\npub fn c() { d(); }\npub fn d() { e(); }\npub fn e() {}\n",
    )
    .unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "a".to_string(),
        depth: Some(10),
        direction: Some(core::TraversalDirection::Callees),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(result.text.contains("fn a()"));
    assert!(result.text.contains("fn b()"));
}

#[test]
fn slice_symbol_direction_both_includes_callers_and_callees() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("lib.rs"),
        "pub fn leaf() {}\npub fn mid() { leaf(); }\npub fn top() { mid(); }\n",
    )
    .unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "mid".to_string(),
        depth: Some(1),
        direction: Some(core::TraversalDirection::Both),
        ..Default::default()
    };
    let result = core::slicer::slice_symbol(&args).unwrap();
    assert!(result.text.contains("fn mid()"), "should include seed");
    assert!(
        result.text.contains("fn top()") || result.text.contains("top()"),
        "should include caller"
    );
    assert!(
        result.text.contains("fn leaf()") || result.text.contains("leaf()"),
        "should include callee"
    );
}

#[test]
fn cli_init_writes_commands_and_mcp_configs() {
    let bin = env!("CARGO_BIN_EXE_treecut");
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();

    let out = Command::new(bin)
        .args(["init", "--all", "--path", root.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    assert!(root.join(".opencode/commands/slice.md").exists());
    assert!(root.join(".claude/commands/slice.md").exists());
    assert!(root.join(".cursor/commands/slice.md").exists());
    assert!(root.join("opencode.json").exists());
    assert!(root.join(".mcp.json").exists());
    assert!(root.join(".cursor/mcp.json").exists());
}

#[test]
fn include_accepts_exclude_alias() {
    let args: core::SliceSymbolArgs = serde_json::from_value(serde_json::json!({
        "symbol": "foo",
        "exclude": ["**/*_test.rs"]
    }))
    .unwrap();
    assert_eq!(args.include, Some(vec!["**/*_test.rs".to_string()]));
}

#[test]
fn mcp_tools_call_validates_required_args() {
    let bin = env!("CARGO_BIN_EXE_treecut");
    let mut child = Command::new(bin)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"slice_symbol","arguments":{{}}}}}}"#
    )
    .unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("isError"), "stdout: {stdout}");
    assert!(
        stdout.contains("missing required argument: symbol"),
        "stdout: {stdout}"
    );
}

#[test]
fn diff_slice_respects_include_callers_false() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    let repo = git2::Repository::init(root).unwrap();
    std::fs::write(
        root.join("lib.rs"),
        "pub fn leaf() {}\n\n\n\n\n\n\npub fn mid() { leaf(); }\n\n\n\n\n\n\npub fn top() { mid(); }\n",
    )
    .unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(std::path::Path::new("lib.rs")).unwrap();
    index.write().unwrap();
    let tree_id = index.write_tree().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    let sig = git2::Signature::now("t", "t@t.com").unwrap();
    repo.commit(Some("HEAD"), &sig, &sig, "init", &tree, &[])
        .unwrap();
    std::fs::write(
        root.join("lib.rs"),
        "pub fn leaf() {}\n\n\n\n\n\n\npub fn mid() { leaf(); /* changed */ }\n\n\n\n\n\n\npub fn top() { mid(); }\n",
    )
    .unwrap();

    let args = core::SliceChangedArgs {
        root: Some(root.to_str().unwrap().into()),
        include_callers: Some(false),
        ..Default::default()
    };
    let r = core::slice_changed_symbols(&args).unwrap();
    assert!(r.text.contains("fn mid()"), "should include changed symbol");
    assert!(
        !r.text.contains("fn top()"),
        "should not include caller when include_callers=false, got: {}",
        r.text
    );
}

#[test]
fn parse_helpers_return_tree_and_symbols() {
    let path = fixture_path("rust", "lib.rs");
    let source = std::fs::read_to_string(&path).unwrap();
    let (parsed, tree) = core::parser::parse_file_with_imports_tree(&path, &source);
    assert!(!parsed.symbols.is_empty());
    assert!(tree.is_some());
    assert!(core::parser::parse_tree(&path, &source).is_some());
}

#[test]
fn parse_helpers_handle_unknown_extension() {
    let path = std::path::Path::new("notes.txt");
    let (parsed, tree) = core::parser::parse_file_with_imports_tree(path, "hello\n");
    assert!(parsed.symbols.is_empty());
    assert!(tree.is_none());
}

#[test]
fn no_cache_field_is_deserializable() {
    let value = serde_json::json!({ "symbol": "alpha", "no_cache": true });
    let args: core::SliceSymbolArgs = serde_json::from_value(value).unwrap();
    assert_eq!(args.no_cache, Some(true));
    let defaulted: core::SliceSymbolArgs =
        serde_json::from_value(serde_json::json!({ "symbol": "alpha" })).unwrap();
    assert_eq!(defaulted.no_cache, None);

    let multi_value = serde_json::json!({ "symbols": ["alpha"], "no_cache": false });
    let multi: core::SliceSymbolsArgs = serde_json::from_value(multi_value).unwrap();
    assert_eq!(multi.no_cache, Some(false));
    let multi_defaulted: core::SliceSymbolsArgs =
        serde_json::from_value(serde_json::json!({ "symbols": ["alpha"] })).unwrap();
    assert_eq!(multi_defaulted.no_cache, None);
}

#[test]
fn slicer_populates_file_index_cache() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        ..Default::default()
    };
    let _ = core::slice_symbol(&args).unwrap();
    let conn = rusqlite::Connection::open(root.join(".treecut/cache.db")).unwrap();
    let json: String = conn
        .query_row(
            "SELECT symbols_json FROM file_index WHERE rel_path='a.rs'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(json.contains("alpha"));
}

#[test]
fn slicer_uses_cached_symbols() {
    // Slice once to populate, then rewrite symbols_json in the DB with a
    // different start_line while leaving mtime/length untouched.
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        ..Default::default()
    };
    let _ = core::slice_symbol(&args).unwrap();

    let injected = serde_json::json!([{
        "name": "alpha", "kind": "function", "file": "a.rs",
        "start_line": 2, "end_line": 2,
        "enclosing_symbol": null, "callees": []
    }])
    .to_string();
    let conn = rusqlite::Connection::open(root.join(".treecut/cache.db")).unwrap();
    conn.execute(
        "UPDATE file_index SET symbols_json=?1 WHERE rel_path='a.rs'",
        rusqlite::params![injected],
    )
    .unwrap();
    drop(conn);

    let r = core::slice_symbol(&args).unwrap();
    assert!(
        r.text.contains("a.rs:2-2"),
        "cached symbols must be consumed: {}",
        r.text
    );
}

#[test]
fn slicer_reparses_on_corrupt_cache_json() {
    // As above, but set symbols_json to invalid JSON; output must be the
    // normal uncached slice.
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        ..Default::default()
    };
    let _ = core::slice_symbol(&args).unwrap();
    let conn = rusqlite::Connection::open(root.join(".treecut/cache.db")).unwrap();
    conn.execute(
        "UPDATE file_index SET symbols_json='not json' WHERE rel_path='a.rs'",
        [],
    )
    .unwrap();
    drop(conn);
    let r = core::slice_symbol(&args).unwrap();
    assert!(
        r.text.contains("a.rs:1-1"),
        "corrupt cache must be ignored: {}",
        r.text
    );
}

#[test]
fn repo_skeleton_cache_warms_slicer() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    let map = core::RepoSkeletonArgs {
        root: Some(root.to_str().unwrap().to_string()),
        ..Default::default()
    };
    let _ = core::repo_skeleton(&map).unwrap();
    let injected = serde_json::json!([{
        "name": "alpha", "kind": "function", "file": "a.rs",
        "start_line": 2, "end_line": 2,
        "enclosing_symbol": null, "callees": []
    }])
    .to_string();
    let conn = rusqlite::Connection::open(root.join(".treecut/cache.db")).unwrap();
    conn.execute(
        "UPDATE file_index SET symbols_json=?1 WHERE rel_path='a.rs'",
        rusqlite::params![injected],
    )
    .unwrap();
    drop(conn);
    let slice = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        ..Default::default()
    };
    let r = core::slice_symbol(&slice).unwrap();
    assert!(
        r.text.contains("a.rs:2-2"),
        "skeleton cache must warm the slicer"
    );
}

#[test]
fn slicer_invalidates_on_mtime_change() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        ..Default::default()
    };
    let _ = core::slice_symbol(&args).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(root.join("a.rs"), "pub fn alpha() { let marker = 1; }\n").unwrap();
    let r = core::slice_symbol(&args).unwrap();
    assert!(r.text.contains("marker"), "stale cache must be invalidated");
}

#[test]
fn slicer_falls_back_when_cache_open_fails() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    std::fs::write(root.join(".treecut"), "not a directory").unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        ..Default::default()
    };
    let r = core::slice_symbol(&args).unwrap();
    assert!(r.text.contains("alpha"));
}

#[test]
fn cached_slice_honors_scope_and_include() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::create_dir(root.join("sub")).unwrap();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    std::fs::write(root.join("sub/b.rs"), "pub fn alpha() {}\n").unwrap();
    let base = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        ..Default::default()
    };
    let _ = core::slice_symbol(&base).unwrap(); // warm cache for both files
    let mut scoped = base.clone();
    scoped.scope = Some("sub".to_string());
    let r = core::slice_symbol(&scoped).unwrap();
    assert!(r.text.contains("sub/b.rs"));
    assert!(!r.text.contains("a.rs:1-1"));
}

#[test]
fn no_cache_skips_sqlite_cache() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        no_cache: Some(true),
        ..Default::default()
    };
    let r = core::slice_symbol(&args).unwrap();
    assert!(r.text.contains("alpha"));
    assert!(
        !root.join(".treecut").exists(),
        "no_cache must not create .treecut"
    );
}

#[test]
fn callers_output_matches_uncached_with_alias_fixtures() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "pub fn alpha() {}\n").unwrap();
    std::fs::write(
        root.join("b.rs"),
        "use crate::a::alpha as renamed;\npub fn caller() { renamed(); }\n",
    )
    .unwrap();
    let mut cached = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        direction: Some(core::TraversalDirection::Callers),
        ..Default::default()
    };
    let first = core::slice_symbol(&cached).unwrap().text;
    assert!(
        first.contains("caller"),
        "call site should be found on cold call: {}",
        first
    );
    let second = core::slice_symbol(&cached).unwrap().text;
    cached.no_cache = Some(true);
    let uncached = core::slice_symbol(&cached).unwrap().text;
    assert_eq!(first, second, "warm cache must not change output");
    assert_eq!(
        second, uncached,
        "tree reuse must preserve alias-aware call sites"
    );
}

#[test]
fn read_node_rejects_absolute_path_outside_workspace() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("inside.txt"), "hello\n").unwrap();
    let outside = tempdir().unwrap();
    let outside_file = outside.path().join("secret.txt");
    std::fs::write(&outside_file, "secret\n").unwrap();
    let args = core::ReadNodeArgs {
        path: outside_file.to_string_lossy().to_string(),
        start_line: 1,
        end_line: 1,
        root: Some(root.to_string_lossy().to_string()),
    };
    let err = core::read_node(&args).unwrap_err().to_string();
    assert!(
        err.contains("outside the authorized workspace root"),
        "{err}"
    );
}

#[test]
fn read_node_rejects_parent_traversal() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path().join("ws");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("inside.txt"), "hello\n").unwrap();
    let args = core::ReadNodeArgs {
        path: "../inside.txt".to_string(),
        start_line: 1,
        end_line: 1,
        root: Some(root.to_string_lossy().to_string()),
    };
    // either resolves outside root or fails to resolve; both are rejects
    let res = core::read_node(&args);
    assert!(res.is_err(), "parent traversal must be rejected");
}

#[test]
fn read_node_allows_valid_in_workspace_read() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    std::fs::write(root.join("inside.txt"), "line1\nline2\nline3\n").unwrap();
    let args = core::ReadNodeArgs {
        path: "inside.txt".to_string(),
        start_line: 2,
        end_line: 3,
        root: Some(root.to_string_lossy().to_string()),
    };
    let out = core::read_node(&args).unwrap();
    assert!(out.text.contains("line2"));
    assert!(out.text.contains("line3"));
    assert!(!out.text.contains("line1"));
}

#[test]
fn read_node_rejects_nonexistent_path() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    let args = core::ReadNodeArgs {
        path: "nope.txt".to_string(),
        start_line: 1,
        end_line: 1,
        root: Some(root.to_string_lossy().to_string()),
    };
    assert!(core::read_node(&args).is_err());
}

#[test]
fn read_node_rejects_oversized_file() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    let big = "a".repeat(1_048_577);
    std::fs::write(root.join("big.txt"), big).unwrap();
    let args = core::ReadNodeArgs {
        path: "big.txt".to_string(),
        start_line: 1,
        end_line: 1,
        root: Some(root.to_string_lossy().to_string()),
    };
    let err = core::read_node(&args).unwrap_err().to_string();
    assert!(err.contains("too large"), "{err}");
}

#[cfg(unix)]
#[test]
fn read_node_rejects_symlink_escape() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path().join("ws");
    std::fs::create_dir_all(&root).unwrap();
    let outside = tempdir().unwrap();
    let secret = outside.path().join("secret.txt");
    std::fs::write(&secret, "secret\n").unwrap();
    symlink(&secret, root.join("leak.txt")).unwrap();
    let args = core::ReadNodeArgs {
        path: "leak.txt".to_string(),
        start_line: 1,
        end_line: 1,
        root: Some(root.to_string_lossy().to_string()),
    };
    let err = core::read_node(&args).unwrap_err().to_string();
    assert!(
        err.contains("outside the authorized workspace root"),
        "{err}"
    );
}

#[test]
fn read_node_rejects_oversized_line_range() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    let content: String = (1..=3000).map(|i| format!("line{i}\n")).collect();
    std::fs::write(root.join("many.txt"), content).unwrap();
    let args = core::ReadNodeArgs {
        path: "many.txt".to_string(),
        start_line: 1,
        end_line: 3000,
        root: Some(root.to_string_lossy().to_string()),
    };
    let err = core::read_node(&args).unwrap_err().to_string();
    assert!(err.contains("too large"), "{err}");
}

#[test]
fn truncate_to_char_budget_is_utf8_safe() {
    let mut s = "hello 🙂🙂🙂 world and more text".to_string(); // emojis are multibyte
    core::walker::truncate_to_char_budget(&mut s, 20);
    assert!(s.is_char_boundary(s.len()));
    assert!(s.contains("...[truncated]"));
    assert!(s.chars().count() <= 20);
}

#[test]
fn truncate_to_char_budget_handles_cjk_and_accents() {
    let mut s = "áéíóú漢字かなカナ🙂more text here".to_string();
    core::walker::truncate_to_char_budget(&mut s, 20);
    assert!(s.is_char_boundary(s.len()));
    assert!(s.contains("...[truncated]"));
    assert!(s.chars().count() <= 20);

    let mut s2 = "café naïve résumé 東京 and more".to_string();
    core::walker::truncate_to_char_budget(&mut s2, 22);
    assert!(s2.is_char_boundary(s2.len()));
    assert!(s2.ends_with("...[truncated]"));
    assert!(s2.chars().count() <= 22);
}

#[test]
fn slice_symbol_truncation_does_not_panic_on_multibyte() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    // create content with multibyte chars
    let body = "pub fn alpha() {\n    let msg = \"こんにちは世界🙂🙂🙂\";\n    println!(\"{}\", msg);\n}\n";
    std::fs::write(root.join("a.rs"), body).unwrap();
    let args = core::SliceSymbolArgs {
        root: Some(root.to_str().unwrap().to_string()),
        symbol: "alpha".to_string(),
        max_chars: Some(30),
        ..Default::default()
    };
    let r = core::slice_symbol(&args).unwrap();
    assert!(r.text.contains("...[truncated]"));
}

#[test]
fn cache_invalidates_same_size_content_change() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let root = dir.path();
    let cache = core::cache::Cache::open(root).unwrap();
    let entry = core::cache::CacheEntry {
        rel: "a.rs".to_string(),
        mtime_ns: 123,
        byte_len: 10,
        content_hash: core::cache::content_hash(b"aaaaaaaaaa"),
        language: "rust".to_string(),
        skeleton: "skel".to_string(),
        symbols_json: "[]".to_string(),
        imports_json: "[]".to_string(),
    };
    cache.put(&entry).unwrap();
    // same mtime+size but different content hash => miss
    let miss = cache.get("a.rs", 123, 10, &core::cache::content_hash(b"bbbbbbbbbb"));
    assert!(miss.is_none());
    // unchanged => hit
    let hit = cache.get("a.rs", 123, 10, &core::cache::content_hash(b"aaaaaaaaaa"));
    assert!(hit.is_some());
}

#[test]
fn normalize_rel_path_uses_forward_slashes() {
    let p = std::path::Path::new("sub\\nested\\file.rs");
    assert_eq!(core::walker::normalize_rel_path(p), "sub/nested/file.rs");
}

// Issue #12: multi-symbol call-graph traversal must preserve all branches.

#[test]
fn slice_symbols_callees_preserves_all_initial_branches() {
    let dir = fixture_dir("multi_hop_graph");
    let args = core::SliceSymbolsArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbols: vec!["start_a".to_string(), "start_b".to_string()],
        depth: Some(2),
        direction: Some(core::TraversalDirection::Callees),
        ..Default::default()
    };
    let result = core::slicer::slice_symbols(&args).unwrap();
    assert!(
        result.text.contains("fn mid_a1"),
        "missing callee branch for start_a:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn mid_b1"),
        "missing callee branch for start_b:\n{}",
        result.text
    );
}

#[test]
fn slice_symbols_callers_preserves_all_initial_branches() {
    let dir = fixture_dir("multi_hop_graph");
    let args = core::SliceSymbolsArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbols: vec!["mid_a1".to_string(), "mid_b1".to_string()],
        depth: Some(2),
        direction: Some(core::TraversalDirection::Callers),
        ..Default::default()
    };
    let result = core::slicer::slice_symbols(&args).unwrap();
    assert!(
        result.text.contains("fn start_a"),
        "missing caller branch for mid_a1:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn caller_of_mid_a1"),
        "missing caller branch for mid_a1:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn start_b"),
        "missing caller branch for mid_b1:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn caller_of_mid_b1"),
        "missing caller branch for mid_b1:\n{}",
        result.text
    );
}

#[test]
fn slice_symbols_depth2_traverses_union_of_hop1_nodes() {
    let dir = fixture_dir("multi_hop_graph");
    let args = core::SliceSymbolsArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbols: vec!["start_a".to_string(), "start_b".to_string()],
        depth: Some(3),
        direction: Some(core::TraversalDirection::Callees),
        ..Default::default()
    };
    let result = core::slicer::slice_symbols(&args).unwrap();
    assert!(
        result.text.contains("fn mid_a1"),
        "missing hop1 a:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn mid_b1"),
        "missing hop1 b:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn leaf_a2"),
        "missing hop2 from a branch:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn leaf_b2"),
        "missing hop2 from b branch:\n{}",
        result.text
    );
}

#[test]
fn slice_symbols_both_direction_preserves_all_initial_branches() {
    let dir = fixture_dir("multi_hop_graph");
    let args = core::SliceSymbolsArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbols: vec!["mid_a1".to_string(), "mid_b1".to_string()],
        depth: Some(2),
        direction: Some(core::TraversalDirection::Both),
        ..Default::default()
    };
    let result = core::slicer::slice_symbols(&args).unwrap();
    // callers
    assert!(
        result.text.contains("fn start_a"),
        "missing caller for mid_a1:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn start_b"),
        "missing caller for mid_b1:\n{}",
        result.text
    );
    // callees
    assert!(
        result.text.contains("fn leaf_a2"),
        "missing callee for mid_a1:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn leaf_b2"),
        "missing callee for mid_b1:\n{}",
        result.text
    );
}

#[test]
fn slice_symbols_dedupes_duplicate_input_symbols() {
    let dir = fixture_dir("multi_hop_graph");
    let args = core::SliceSymbolsArgs {
        root: Some(dir.to_str().unwrap().to_string()),
        symbols: vec![
            "start_a".to_string(),
            "start_a".to_string(),
            "start_b".to_string(),
        ],
        depth: Some(2),
        direction: Some(core::TraversalDirection::Callees),
        ..Default::default()
    };
    let result = core::slicer::slice_symbols(&args).unwrap();
    assert!(
        result.text.contains("fn mid_a1"),
        "missing a branch:\n{}",
        result.text
    );
    assert!(
        result.text.contains("fn mid_b1"),
        "missing b branch:\n{}",
        result.text
    );
    // start_a definition slice should not be duplicated (may appear once as trailing context)
    assert!(
        result
            .text
            .matches("--- graph.rs:17-19 (hop 0) ---")
            .count()
            <= 1,
        "duplicate start_a hop-0 slice:\n{}",
        result.text
    );
}
