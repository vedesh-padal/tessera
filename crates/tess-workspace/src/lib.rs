//! File discovery, package manifests, ignore rules.
//!
//! One workspace root is walked with the `ignore` crate (`03 §6.2`), bounded to
//! [`MAX_FILES`] candidates and [`MAX_FILE_BYTES`] per file. Every file is
//! canonicalized inside the canonical root; anything that escapes, or a symlink
//! whose target escapes, is refused and reported rather than read (`06 §14`).

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

use ignore::WalkBuilder;

/// The file cap for one workspace walk (`TASK-031`).
pub const MAX_FILES: usize = 5_000;
/// Files larger than this are skipped with a diagnostic (`03 §6.2`).
pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// Built-in directory excludes from `03 §6.2` (dot directories are hidden).
const EXCLUDED_DIRS: &[&str] = &[
    "target",
    "node_modules",
    "dist",
    "build",
    "out",
    "bin",
    "vendor",
    "third_party",
    "venv",
    "__pycache__",
];

/// Why a workspace root could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceError {
    InvalidUri(String),
    Canonicalize { path: PathBuf, message: String },
    NotDirectory(PathBuf),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUri(uri) => write!(f, "invalid workspace folder URI: {uri}"),
            Self::Canonicalize { path, message } => {
                write!(f, "cannot canonicalize {}: {message}", path.display())
            }
            Self::NotDirectory(path) => write!(f, "{} is not a directory", path.display()),
        }
    }
}

impl std::error::Error for WorkspaceError {}

/// A skipped or refused path reported to the indexer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnostic {
    OversizedFile { path: String, bytes: u64 },
    RefusedPath { path: String, reason: String },
    FileCap { limit: usize },
    UnreadablePath { path: String, reason: String },
}

impl Diagnostic {
    /// One human-readable line; the daemon forwards it as `index/progress`.
    pub fn message(&self) -> String {
        match self {
            Self::OversizedFile { path, bytes } => format!(
                "skipped oversized file: {path} ({:.1} MB > {} MB limit)",
                *bytes as f64 / (1024.0 * 1024.0),
                MAX_FILE_BYTES / (1024 * 1024)
            ),
            Self::RefusedPath { path, reason } => {
                format!("refused path outside workspace: {path} ({reason})")
            }
            Self::FileCap { limit } => {
                format!("stopped after {limit} files: workspace file cap reached")
            }
            Self::UnreadablePath { path, reason } => {
                format!("skipped unreadable path: {path} ({reason})")
            }
        }
    }
}

/// One discovered file, addressed both workspace-relative and canonically.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceFile {
    /// Workspace-relative POSIX path, used as the adapter's file path.
    pub path: String,
    /// Canonical absolute path inside the canonical root.
    pub absolute: PathBuf,
    pub bytes: u64,
}

/// The bounded, contained file list for one workspace root.
#[derive(Debug, Clone)]
pub struct WorkspaceWalk {
    pub root: PathBuf,
    pub files: Vec<WorkspaceFile>,
    pub diagnostics: Vec<Diagnostic>,
    /// Deterministic hash input for layout seeding, independent of checkout path.
    pub fingerprint: String,
}

/// A Rust crate root discovered through a `Cargo.toml` under the workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateRoot {
    /// Manifest path, workspace-relative POSIX.
    pub manifest: String,
    /// `[package] name`, or a directory-derived fallback.
    pub name: String,
    /// Crate root file, workspace-relative POSIX (`src/lib.rs` or `src/main.rs`).
    pub root: String,
}

/// Parses a `file://` URI (with percent-encoding) into a filesystem path.
pub fn root_from_uri(uri: &str) -> Result<PathBuf, WorkspaceError> {
    let raw = if let Some(rest) = uri.strip_prefix("file://") {
        if let Some(after) = rest.strip_prefix("localhost") {
            after.to_owned()
        } else if rest.starts_with('/') {
            rest.to_owned()
        } else {
            return Err(WorkspaceError::InvalidUri(uri.to_owned()));
        }
    } else if uri.starts_with('/') {
        uri.to_owned()
    } else {
        return Err(WorkspaceError::InvalidUri(uri.to_owned()));
    };
    if !raw.starts_with('/') {
        return Err(WorkspaceError::InvalidUri(uri.to_owned()));
    }
    let decoded = percent_decode(&raw)?;
    Ok(PathBuf::from(decoded))
}

fn percent_decode(text: &str) -> Result<String, WorkspaceError> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let Some(high) = bytes.get(index + 1).and_then(|byte| hex(*byte)) else {
                return Err(WorkspaceError::InvalidUri(text.to_owned()));
            };
            let Some(low) = bytes.get(index + 2).and_then(|byte| hex(*byte)) else {
                return Err(WorkspaceError::InvalidUri(text.to_owned()));
            };
            out.push((high << 4) | low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).map_err(|_| WorkspaceError::InvalidUri(text.to_owned()))
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Canonicalizes the root and verifies it is a directory.
pub fn canonical_root(path: &Path) -> Result<PathBuf, WorkspaceError> {
    let canonical = fs::canonicalize(path).map_err(|error| WorkspaceError::Canonicalize {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    let metadata = fs::metadata(&canonical).map_err(|error| WorkspaceError::Canonicalize {
        path: canonical.clone(),
        message: error.to_string(),
    })?;
    if !metadata.is_dir() {
        return Err(WorkspaceError::NotDirectory(canonical));
    }
    Ok(canonical)
}

/// Walks one workspace root with `.gitignore`/`.ignore` rules.
///
/// Hidden entries and `target/` directories are skipped. Only supported source
/// files and manifests are collected; everything else is ignored. A path whose
/// canonical target leaves the root is refused with a diagnostic.
pub fn walk_workspace(root: &Path) -> Result<WorkspaceWalk, WorkspaceError> {
    let root = canonical_root(root)?;
    let mut files = Vec::new();
    let mut diagnostics = Vec::new();
    let mut candidates = 0usize;
    let mut cap_reported = false;

    let mut builder = WalkBuilder::new(&root);
    builder
        .hidden(true)
        .parents(false)
        .git_global(false)
        .git_ignore(true)
        .git_exclude(true)
        .require_git(false)
        .follow_links(false)
        .sort_by_file_path(|left, right| left.cmp(right));
    builder.filter_entry(|entry| {
        let excluded = entry.depth() > 0
            && entry.file_type().is_some_and(|kind| kind.is_dir())
            && EXCLUDED_DIRS
                .iter()
                .any(|name| entry.file_name() == OsStr::new(name));
        !excluded
    });

    for result in builder.build() {
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                diagnostics.push(Diagnostic::UnreadablePath {
                    path: "<walk>".to_owned(),
                    reason: error.to_string(),
                });
                continue;
            }
        };
        if entry.depth() == 0 {
            continue;
        }

        let path = entry.path();
        let relative = match relative_posix(&root, path) {
            Some(relative) => relative,
            None => {
                diagnostics.push(Diagnostic::RefusedPath {
                    path: path.display().to_string(),
                    reason: "path is not valid UTF-8 inside the root".to_owned(),
                });
                continue;
            }
        };

        if entry.path_is_symlink() {
            match fs::canonicalize(path) {
                Ok(canonical) if canonical.starts_with(&root) => match fs::metadata(&canonical) {
                    Ok(metadata) if metadata.is_file() => {
                        if !consider(&mut candidates, &mut diagnostics, &mut cap_reported) {
                            break;
                        }
                        let bytes = metadata.len();
                        if bytes > MAX_FILE_BYTES {
                            diagnostics.push(Diagnostic::OversizedFile {
                                path: relative,
                                bytes,
                            });
                            continue;
                        }
                        if !is_candidate(path) {
                            continue;
                        }
                        files.push(WorkspaceFile {
                            path: relative,
                            absolute: canonical,
                            bytes,
                        });
                    }
                    Ok(_) => {}
                    Err(error) => diagnostics.push(Diagnostic::UnreadablePath {
                        path: relative,
                        reason: error.to_string(),
                    }),
                },
                Ok(_) => diagnostics.push(Diagnostic::RefusedPath {
                    path: relative,
                    reason: "symlink target escapes the workspace root".to_owned(),
                }),
                Err(error) => diagnostics.push(Diagnostic::RefusedPath {
                    path: relative,
                    reason: format!("symlink target unavailable: {error}"),
                }),
            }
            continue;
        }

        let Some(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        if !consider(&mut candidates, &mut diagnostics, &mut cap_reported) {
            break;
        }

        let canonical = match fs::canonicalize(path) {
            Ok(canonical) if canonical.starts_with(&root) => canonical,
            Ok(_) => {
                diagnostics.push(Diagnostic::RefusedPath {
                    path: relative,
                    reason: "canonical path escapes the workspace root".to_owned(),
                });
                continue;
            }
            Err(error) => {
                diagnostics.push(Diagnostic::RefusedPath {
                    path: relative,
                    reason: format!("cannot canonicalize: {error}"),
                });
                continue;
            }
        };
        let metadata = match fs::metadata(&canonical) {
            Ok(metadata) => metadata,
            Err(error) => {
                diagnostics.push(Diagnostic::UnreadablePath {
                    path: relative,
                    reason: error.to_string(),
                });
                continue;
            }
        };
        let bytes = metadata.len();
        if bytes > MAX_FILE_BYTES {
            diagnostics.push(Diagnostic::OversizedFile {
                path: relative,
                bytes,
            });
            continue;
        }
        if !is_candidate(path) {
            continue;
        }
        files.push(WorkspaceFile {
            path: relative,
            absolute: canonical,
            bytes,
        });
    }

    files.sort_by(|left, right| left.path.cmp(&right.path));
    let mut fingerprint = String::new();
    for file in &files {
        fingerprint.push_str(&file.path);
        fingerprint.push(':');
        fingerprint.push_str(&file.bytes.to_string());
        fingerprint.push('\n');
    }

    Ok(WorkspaceWalk {
        root,
        files,
        diagnostics,
        fingerprint,
    })
}

fn consider(
    candidates: &mut usize,
    diagnostics: &mut Vec<Diagnostic>,
    cap_reported: &mut bool,
) -> bool {
    if *candidates >= MAX_FILES {
        if !*cap_reported {
            *cap_reported = true;
            diagnostics.push(Diagnostic::FileCap { limit: MAX_FILES });
        }
        return false;
    }
    *candidates += 1;
    true
}

fn is_candidate(path: &Path) -> bool {
    path.file_name() == Some(OsStr::new("Cargo.toml")) || path.extension() == Some(OsStr::new("rs"))
}

fn relative_posix(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let mut parts = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_str()?.to_owned()),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

/// Finds each `Cargo.toml` in the walk and its existing crate roots.
///
/// Roots are resolved from the workspace-relative walk list, so a crate root
/// that was ignored, oversized, or refused can never be parsed here.
pub fn crate_roots(walk: &WorkspaceWalk) -> Vec<CrateRoot> {
    let files: BTreeMap<&str, &WorkspaceFile> = walk
        .files
        .iter()
        .map(|file| (file.path.as_str(), file))
        .collect();
    let mut out = Vec::new();
    for file in &walk.files {
        if file.path.rsplit('/').next() != Some("Cargo.toml") {
            continue;
        }
        let directory = file.path.rsplit_once('/').map_or("", |(dir, _)| dir);
        let fallback = directory
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("workspace")
            .to_owned();
        let name = fs::read_to_string(&file.absolute)
            .ok()
            .and_then(|manifest| package_name(&manifest))
            .unwrap_or(fallback);
        for candidate in ["src/lib.rs", "src/main.rs"] {
            let root = if directory.is_empty() {
                candidate.to_owned()
            } else {
                format!("{directory}/{candidate}")
            };
            if files.contains_key(root.as_str()) {
                out.push(CrateRoot {
                    manifest: file.path.clone(),
                    name: name.clone(),
                    root,
                });
            }
        }
    }
    out.sort_by(|left, right| {
        left.manifest
            .cmp(&right.manifest)
            .then_with(|| root_order(&left.root).cmp(&root_order(&right.root)))
            .then_with(|| left.root.cmp(&right.root))
    });
    out
}

fn root_order(root: &str) -> u8 {
    if root.ends_with("/src/lib.rs") || root == "src/lib.rs" {
        0
    } else {
        1
    }
}

/// Extracts `[package] name = "..."` without a TOML dependency.
fn package_name(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for raw in manifest.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            in_package = header.trim() == "package";
            continue;
        }
        if !in_package {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "name" {
            continue;
        }
        let value = value.trim();
        let quote = value.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let rest = &value[quote.len_utf8()..];
        let end = rest.find(quote)?;
        return Some(rest[..end].to_owned());
    }
    None
}

fn strip_comment(line: &str) -> &str {
    let mut in_string: Option<char> = None;
    for (index, character) in line.char_indices() {
        match (in_string, character) {
            (Some(quote), c) if c == quote => in_string = None,
            (None, '"' | '\'') => in_string = Some(character),
            (None, '#') => return &line[..index],
            _ => {}
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_workspace() -> PathBuf {
        let id = COUNTER.fetch_add(1, AtomicOrdering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("tessera-workspace-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("src")).unwrap();
        path
    }

    fn fixture_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small")
    }

    #[test]
    fn the_fixture_walk_skips_target_and_lists_cargo_and_sources() {
        let walk = walk_workspace(&fixture_root()).expect("fixture walk");
        let paths: Vec<&str> = walk.files.iter().map(|file| file.path.as_str()).collect();

        assert_eq!(paths, ["Cargo.toml", "src/lib.rs", "src/other.rs"]);
        assert!(walk.diagnostics.is_empty(), "{:?}", walk.diagnostics);
        assert_eq!(
            crate_roots(&walk),
            [CrateRoot {
                manifest: "Cargo.toml".to_owned(),
                name: "rust-small".to_owned(),
                root: "src/lib.rs".to_owned(),
            }]
        );
    }

    #[test]
    fn hidden_ignored_and_target_files_are_not_walked() {
        let root = temp_workspace();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.0.0\"\n",
        )
        .unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn kept() {}\n").unwrap();
        fs::write(root.join(".dot.rs"), "pub fn dot() {}\n").unwrap();
        fs::write(root.join(".gitignore"), "src/ignored.rs\n").unwrap();
        fs::write(root.join("src/ignored.rs"), "pub fn ignored() {}\n").unwrap();
        fs::create_dir_all(root.join("target/debug")).unwrap();
        fs::write(root.join("target/debug/gen.rs"), "pub fn generated() {}\n").unwrap();

        fs::write(root.join("src/.hidden.rs"), "pub fn hidden() {}\n").unwrap();

        let walk = walk_workspace(&root).expect("walk");
        let paths: Vec<&str> = walk.files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["Cargo.toml", "src/lib.rs"]);
        assert!(walk.diagnostics.is_empty(), "{:?}", walk.diagnostics);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_oversized_file_is_skipped_and_reported() {
        let root = temp_workspace();
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"big\"\n").unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn tiny() {}\n").unwrap();
        fs::write(
            root.join("src/huge.rs"),
            vec![b'x'; usize::try_from(MAX_FILE_BYTES).unwrap() + 1],
        )
        .unwrap();

        let walk = walk_workspace(&root).expect("walk");
        let paths: Vec<&str> = walk.files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["Cargo.toml", "src/lib.rs"]);
        assert!(
            walk.diagnostics.iter().any(|diagnostic| matches!(
                diagnostic,
                Diagnostic::OversizedFile { path, bytes }
                    if path == "src/huge.rs" && *bytes > MAX_FILE_BYTES
            )),
            "{:?}",
            walk.diagnostics
        );
        assert!(
            Diagnostic::OversizedFile {
                path: "src/huge.rs".to_owned(),
                bytes: MAX_FILE_BYTES + 1
            }
            .message()
            .contains("huge.rs")
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_pointing_outside_the_root_is_refused() {
        use std::os::unix::fs::symlink;

        let root = temp_workspace();
        let outside = temp_workspace();
        fs::write(outside.join("secret.rs"), "pub fn secret() {}\n").unwrap();
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"links\"\n").unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn safe() {}\n").unwrap();
        symlink(outside.join("secret.rs"), root.join("src/escape.rs")).unwrap();

        let walk = walk_workspace(&root).expect("walk");
        let paths: Vec<&str> = walk.files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["Cargo.toml", "src/lib.rs"]);
        assert!(
            walk.diagnostics.iter().any(|diagnostic| matches!(
                diagnostic,
                Diagnostic::RefusedPath { path, reason }
                    if path == "src/escape.rs" && reason.contains("escapes")
            )),
            "{:?}",
            walk.diagnostics
        );

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    fn file_uris_percent_decode_and_reject_other_schemes() {
        assert_eq!(
            root_from_uri("file:///tmp/a%20b/rust-small").unwrap(),
            PathBuf::from("/tmp/a b/rust-small")
        );
        assert_eq!(
            root_from_uri("file://localhost/tmp/demo").unwrap(),
            PathBuf::from("/tmp/demo")
        );
        assert!(matches!(
            root_from_uri("https://example.com/demo"),
            Err(WorkspaceError::InvalidUri(_))
        ));
        assert!(matches!(
            root_from_uri("file:///tmp/%zz"),
            Err(WorkspaceError::InvalidUri(_))
        ));
    }

    #[test]
    fn manifest_name_parsing_ignores_other_sections_and_comments() {
        let manifest = r#"
# name = "wrong"
[workspace]
name = "also-wrong"
[package]
name = "right" # trailing
version = "0.1.0"
"#;
        assert_eq!(package_name(manifest).as_deref(), Some("right"));
    }
}
