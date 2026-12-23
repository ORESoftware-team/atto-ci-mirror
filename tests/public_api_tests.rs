//! Integration tests exercising the public API of `ah-policy-checker` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_policy_checker::prohibited_path;

#[test]
fn rust_and_markdown_paths_are_allowed() {
    assert!(!prohibited_path("src/main.rs"));
    assert!(!prohibited_path("docs/TESTING.md"));
    assert!(!prohibited_path("Cargo.toml"));
    assert!(!prohibited_path(""));
}

#[test]
fn python_sources_and_lockfiles_are_prohibited() {
    assert!(prohibited_path("src/tool.py"));
    assert!(prohibited_path("src/tool.pyi"));
    assert!(prohibited_path("pkg/module.pyc"));
    assert!(prohibited_path("pyproject.toml"));
    assert!(prohibited_path("nested/Pipfile.lock"));
    assert!(prohibited_path("poetry.lock"));
    assert!(prohibited_path("uv.lock"));
    assert!(prohibited_path("setup.cfg"));
}

#[test]
fn classification_is_case_insensitive() {
    assert!(prohibited_path("src/Tool.PY"));
    assert!(prohibited_path("NESTED/__PYCACHE__/x.py"));
    assert!(!prohibited_path("SRC/Main.RS"));
}

#[test]
fn pycache_and_requirements_rules_hold_at_any_depth() {
    assert!(prohibited_path("__pycache__"));
    assert!(prohibited_path("a/__pycache__/b/c"));
    assert!(prohibited_path("a/dev-requirements.txt"));
    // "requirements" only counts together with a .txt suffix.
    assert!(!prohibited_path("docs/requirements.md"));
    assert!(!prohibited_path("requirements.toml"));
}
