//! Workspace model. A workspace is a folder the user opens (like VS Code).
//! All agents and tools are scoped to the workspace root for safety.

use crate::error::{AppError, AppResult};
use crate::model::WorkspaceInfo;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Workspace {
    pub root: PathBuf,
}

impl Workspace {
    pub fn open(root: impl AsRef<Path>) -> AppResult<Self> {
        let root = root.as_ref();
        if !root.is_dir() {
            return Err(AppError::Config(format!(
                "workspace path is not a directory: {}",
                root.display()
            )));
        }
        let canonical = std::fs::canonicalize(root)?;
        let ade_dir = canonical.join(".ade");
        std::fs::create_dir_all(&ade_dir)?;
        Ok(Workspace { root: canonical })
    }

    pub fn info(&self) -> WorkspaceInfo {
        WorkspaceInfo {
            root: self.root.display().to_string(),
            name: self
                .root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "workspace".into()),
        }
    }

    pub fn db_path(&self) -> PathBuf {
        self.root.join(".ade").join("ade.db")
    }

    /// Resolve a (possibly relative) path against the workspace, ensuring the
    /// result stays within an optional scope sub-path. Rejects path traversal.
    pub fn resolve_scoped(&self, scope: Option<&str>, rel: &str) -> AppResult<PathBuf> {
        let base = match scope {
            Some(s) if !s.is_empty() => self.root.join(s),
            _ => self.root.clone(),
        };
        let candidate = if Path::new(rel).is_absolute() {
            PathBuf::from(rel)
        } else {
            base.join(rel)
        };

        // Normalize without requiring the path to exist.
        let normalized = normalize(&candidate);
        let base_norm = normalize(&base);
        if !normalized.starts_with(&base_norm) {
            return Err(AppError::OutOfScope(rel.to_string()));
        }
        Ok(normalized)
    }
}

/// Lexically normalize a path (resolve `.` and `..`) without touching the FS.
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}
