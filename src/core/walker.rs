use ignore::WalkBuilder;
use std::path::{Path, PathBuf};

/// Normalize a repository-relative path to a stable forward-slash form.
/// This keeps cache keys and serialized output paths consistent across OSes.
pub fn normalize_rel_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Truncate `text` to at most `max_chars` Unicode scalar values, appending a
/// marker that fits within that budget when possible. Safe on UTF-8 boundaries.
pub fn truncate_to_char_budget(text: &mut String, max_chars: usize) {
    const MARKER: &str = "\n...[truncated]";
    let char_count = text.chars().count();
    if char_count <= max_chars {
        return;
    }
    let marker_len = MARKER.chars().count();
    if max_chars <= marker_len {
        let cut_byte = text
            .char_indices()
            .nth(max_chars)
            .map(|(idx, _)| idx)
            .unwrap_or(text.len());
        text.truncate(cut_byte);
        return;
    }
    let content_budget = max_chars.saturating_sub(marker_len);
    let cut_byte = text
        .char_indices()
        .nth(content_budget)
        .map(|(idx, _)| idx)
        .unwrap_or(text.len());
    text.truncate(cut_byte);
    text.push_str(MARKER);
}

pub fn walk_files(root: &Path) -> Vec<PathBuf> {
    WalkBuilder::new(root)
        .hidden(true)
        .git_ignore(true)
        .build()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|e| e.path().to_path_buf())
        .collect()
}

pub fn language_for(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?;
    match ext {
        "rs" => Some("rust"),
        "py" => Some("python"),
        "ts" => Some("typescript"),
        "tsx" => Some("tsx"),
        "go" => Some("go"),
        "java" => Some("java"),
        "c" | "h" => Some("c"),
        "cpp" | "hpp" | "cc" | "cxx" => Some("cpp"),
        // New Tier-2 languages
        "js" | "jsx" | "mjs" | "cjs" => Some("javascript"),
        "cs" => Some("csharp"),
        "rb" | "rake" => Some("ruby"),
        "php" => Some("php"),
        "swift" => Some("swift"),
        "sh" | "bash" => Some("bash"),
        _ => None,
    }
}
