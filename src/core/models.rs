use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TraversalDirection {
    #[default]
    Callers,
    Callees,
    Both,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, Default)]
pub struct RepoSkeletonArgs {
    #[serde(default)]
    pub root: Option<String>,
    #[serde(default)]
    pub max_depth: Option<usize>,
    #[serde(default)]
    pub max_chars: Option<usize>,
    #[serde(default)]
    pub no_cache: Option<bool>,
    #[serde(default)]
    pub stats: Option<bool>,
    #[serde(default)]
    pub scope: Option<String>,
    /// Glob patterns to exclude (matched files are skipped). Serde alias: `exclude`.
    #[serde(default, alias = "exclude")]
    pub include: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, Default)]
pub struct ImportAlias {
    /// Original exported symbol name (e.g., "verify_token")
    pub original: String,
    /// Local alias used in this file (e.g., "check_tok")
    pub alias: String,
    /// Optional module path hint (e.g., "crate::auth" or "./auth")
    pub source_module: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ParsedFile {
    pub symbols: Vec<SymbolInfo>,
    pub imports: Vec<ImportAlias>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, Default)]
pub struct SliceSymbolArgs {
    #[serde(default)]
    pub root: Option<String>,
    pub symbol: String,
    #[serde(default)]
    pub context_lines: Option<usize>,
    #[serde(default)]
    pub max_chars: Option<usize>,
    #[serde(default)]
    pub no_cache: Option<bool>,
    #[serde(default)]
    pub stats: Option<bool>,
    #[serde(default)]
    pub depth: Option<usize>,
    #[serde(default)]
    pub direction: Option<TraversalDirection>,
    #[serde(default)]
    pub scope: Option<String>,
    /// Glob patterns to exclude (matched files are skipped). Serde alias: `exclude`.
    #[serde(default, alias = "exclude")]
    pub include: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, Default)]
pub struct SliceSymbolsArgs {
    #[serde(default)]
    pub root: Option<String>,
    pub symbols: Vec<String>,
    #[serde(default)]
    pub context_lines: Option<usize>,
    #[serde(default)]
    pub max_chars: Option<usize>,
    #[serde(default)]
    pub no_cache: Option<bool>,
    #[serde(default)]
    pub stats: Option<bool>,
    #[serde(default)]
    pub depth: Option<usize>,
    #[serde(default)]
    pub direction: Option<TraversalDirection>,
    #[serde(default)]
    pub scope: Option<String>,
    /// Glob patterns to exclude (matched files are skipped). Serde alias: `exclude`.
    #[serde(default, alias = "exclude")]
    pub include: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, Default)]
pub struct SliceChangedArgs {
    #[serde(default)]
    pub root: Option<String>,
    #[serde(default)]
    pub base_ref: Option<String>,
    #[serde(default)]
    pub include_callers: Option<bool>,
    #[serde(default)]
    pub max_chars: Option<usize>,
    #[serde(default)]
    pub stats: Option<bool>,
    #[serde(default)]
    pub depth: Option<usize>,
    #[serde(default)]
    pub direction: Option<TraversalDirection>,
    #[serde(default)]
    pub scope: Option<String>,
    /// Glob patterns to exclude (matched files are skipped). Serde alias: `exclude`.
    #[serde(default, alias = "exclude")]
    pub include: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ReadNodeArgs {
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    #[serde(default)]
    pub root: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Default)]
pub struct SymbolInfo {
    pub name: String,
    pub kind: String,
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
    #[serde(default)]
    pub enclosing_symbol: Option<String>,
    #[serde(default)]
    pub callees: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Default)]
pub struct SliceStats {
    pub files_scanned: usize,
    pub files_matched: usize,
    pub full_files_bytes: usize,
    pub sliced_bytes: usize,
    pub estimated_tokens_saved: usize,
    pub reduction_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolOutput {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<SliceStats>,
}
