//! Tracked Python artifact classification. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

/// Filename policy subset for Git-style paths; not source or runtime analysis.
pub fn prohibited_path(path: &str) -> bool {
    let normalized = path.to_ascii_lowercase();
    if normalized.split('/').any(|part| part == "__pycache__") {
        return true;
    }
    let basename = normalized.rsplit('/').next().unwrap_or("");
    matches!(
        basename,
        "pyproject.toml" | "pipfile" | "pipfile.lock" | "poetry.lock" | "uv.lock" | "setup.cfg"
    ) || [".py", ".pyi", ".pyw", ".pyc"]
        .iter()
        .any(|suffix| basename.ends_with(suffix))
        || (basename.contains("requirements") && basename.ends_with(".txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forbidden_artifacts_are_case_insensitive() {
        for path in [
            "src/Tool.PY",
            "nested/Pipfile.lock",
            "a/__pycache__/x",
            "a/dev-requirements.txt",
            "pyproject.toml",
        ] {
            assert!(prohibited_path(path));
        }
        for path in ["src/lib.rs", "Cargo.toml", "src/actor.atto", "README.md"] {
            assert!(!prohibited_path(path));
        }
    }
}
