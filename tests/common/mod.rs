// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

//! Shared helpers for the integration tests.

// Each integration test compiles this module into its own binary and only
// uses a subset of the helpers, so the others would be reported as dead code.
#![allow(dead_code)]

use assert_cmd::Command;
use std::path::{Path, PathBuf};

/// Returns the fixtures directory.
pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// Runs `omnilint files` on the given files from the fixtures directory and
/// returns its stderr, with the output lines sorted so that the result is
/// deterministic even when linters run in parallel.
///
/// Asserts that omnilint exits with status 1, i.e. that at least one issue
/// was found.
pub fn run(files: &[&str]) -> String {
    run_command("files", files, &[], 1, &[])
}

/// Runs `omnilint files` on the given files, asserting that omnilint exits
/// with status 0, i.e. that no issues were found.
pub fn run_clean(files: &[&str]) -> String {
    run_command("files", files, &[], 0, &[])
}

/// Runs `omnilint repository` in the fixtures directory (a git repository)
/// and returns its stderr, with the output lines sorted so that the result
/// is deterministic even when linters run in parallel.
///
/// Asserts that omnilint exits with status 1, i.e. that at least one issue
/// was found.
pub fn run_repository() -> String {
    run_command("repository", &[], &[], 1, &[])
}

/// Creates a temporary git repository with the given fixture files (each a
/// `(source, destination)` pair, destination relative to the temp dir but
/// not necessarily under it), an `omnilint.toml` with the given contents,
/// and runs `omnilint repository` inside it.
///
/// Returns its stderr with the output lines sorted so that the result is
/// deterministic even when linters run in parallel.
///
/// Asserts that omnilint exits with status 0, i.e. that no issues were
/// found.
pub fn run_repository_git_with_config(files: &[(&str, &str)], config_contents: &str) -> String {
    let tmp = tempfile::tempdir().unwrap();
    for (src, dst) in files {
        let dst_path = tmp.path().join(dst);
        std::fs::create_dir_all(dst_path.parent().unwrap()).unwrap();
        std::fs::copy(fixtures_dir().join(src), dst_path).unwrap();
    }
    std::fs::write(tmp.path().join("omnilint.toml"), config_contents).unwrap();
    init_git_repo(tmp.path());
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let command = cmd
        .current_dir(tmp.path())
        .env_remove("OMNILINT_CONFIG")
        .arg("repository");
    let output = command.assert().code(0).stdout("");
    let mut lines: Vec<String> = String::from_utf8_lossy(&output.get_output().stderr)
        .lines()
        .map(Into::into)
        .collect();
    if lines.is_empty() {
        return String::new();
    }
    lines.sort();
    lines.join("\n") + "\n"
}

/// Initializes a git repository in the given directory and commits
/// everything in it, so that the files are tracked.
pub fn init_git_repo(dir: &Path) {
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"][..],
        &["commit", "-q", "-m", "test"][..],
    ] {
        let status = std::process::Command::new("git")
            .current_dir(dir)
            .env("GIT_AUTHOR_NAME", "test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed in {}", dir.display());
    }
}

/// Runs `omnilint files` on the given files with a `PATH` that contains no
/// linter tools, so that every linter reports it was not found.
///
/// Asserts that omnilint exits with status 1, since a missing linter counts
/// as an issue.
pub fn run_without_linters(files: &[&str]) -> String {
    run_command_no_config("files", files, &[("PATH", "/nonexistent")], 1, &[])
}

/// Runs `omnilint files --default-linter-mode optional` on the given files
/// with a `PATH` that contains no linter tools.
///
/// Asserts that omnilint exits with status 0, since the missing linters are
/// optional.
pub fn run_ignore_missing_linters(files: &[&str]) -> String {
    run_command_no_config(
        "files",
        files,
        &[("PATH", "/nonexistent")],
        0,
        &["--default-linter-mode", "optional"],
    )
}

/// Runs `omnilint files` on the given files with a `PATH` that contains no
/// linter tools and a config that sets `default_linter_mode = "optional"`.
///
/// Asserts that omnilint exits with status 0, since the missing linters are
/// optional via config.
pub fn run_ignore_missing_linters_config(files: &[&str]) -> String {
    run_with_config(files, "[global]\ndefault_linter_mode = \"optional\"\n", 0)
}

/// Runs `omnilint files` with `--format github-workflow` on the given files
/// with a `PATH` that contains no linter tools.
///
/// Asserts that omnilint exits with status 1, since missing linters count as
/// issues.
pub fn run_github_workflow(files: &[&str]) -> String {
    run_command_no_config(
        "files",
        files,
        &[("PATH", "/nonexistent")],
        1,
        &["--format", "github-workflow"],
    )
}

/// Runs `omnilint files` with `--format json` on the given files with a
/// `PATH` that contains no linter tools.
///
/// Asserts that omnilint exits with status 1, since missing linters count as
/// issues.
pub fn run_json(files: &[&str]) -> String {
    run_command_no_config(
        "files",
        files,
        &[("PATH", "/nonexistent")],
        1,
        &["--format", "json"],
    )
}

/// Runs `omnilint files` with `--format json` and
/// `--default-linter-mode required` on the given files with a `PATH` that
/// contains no linter tools, so that the run fails on the first missing
/// linter.
///
/// Asserts that omnilint exits with status 1, since the required linters
/// cannot be found.
pub fn run_json_required(files: &[&str]) -> String {
    run_command_no_config(
        "files",
        files,
        &[("PATH", "/nonexistent")],
        1,
        &["--format", "json", "--default-linter-mode", "required"],
    )
}

/// Runs `omnilint files` on the given files from a temporary directory that
/// contains an `omnilint.toml` with the given contents and a `PATH` that has
/// no linter tools.
///
/// Asserts that omnilint exits with the given status code.
pub fn run_with_config(files: &[&str], config_contents: &str, code: i32) -> String {
    run_with_config_impl(files, config_contents, code, true)
}

/// Runs `omnilint files` on the given files from a temporary directory that
/// contains an `omnilint.toml` with the given contents. Unlike
/// [`run_with_config`], the real `PATH` is preserved so that linter tools
/// are available.
///
/// Asserts that omnilint exits with the given status code.
pub fn run_with_config_real_path(files: &[&str], config_contents: &str, code: i32) -> String {
    run_with_config_impl(files, config_contents, code, false)
}

fn run_with_config_impl(
    files: &[&str],
    config_contents: &str,
    code: i32,
    empty_path: bool,
) -> String {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("omnilint.toml"), config_contents).unwrap();
    for file in files {
        std::fs::copy(fixtures_dir().join(file), tmp.path().join(file)).unwrap();
    }
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let mut command = cmd
        .current_dir(tmp.path())
        .env_remove("OMNILINT_CONFIG")
        .arg("files");
    for file in files {
        command = command.arg(file);
    }
    if empty_path {
        command = command.env("PATH", "/nonexistent");
    }
    let output = command.assert().code(code).stdout("");
    let mut lines: Vec<String> = String::from_utf8_lossy(&output.get_output().stderr)
        .lines()
        .map(Into::into)
        .collect();
    if lines.is_empty() {
        return String::new();
    }
    lines.sort();
    lines.join("\n") + "\n"
}

/// Runs `omnilint files` on the given files with `OMNILINT_CONFIG` set to
/// the given path and a `PATH` that has no linter tools.
///
/// Asserts that omnilint exits with the given status code.
pub fn run_with_config_env(files: &[&str], config_path: &str, code: i32) -> String {
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let mut command = cmd
        .current_dir(fixtures_dir())
        .env("OMNILINT_CONFIG", config_path)
        .arg("files");
    for file in files {
        command = command.arg(file);
    }
    command = command.env("PATH", "/nonexistent");
    let output = command.assert().code(code).stdout("");
    let mut lines: Vec<String> = String::from_utf8_lossy(&output.get_output().stderr)
        .lines()
        .map(Into::into)
        .collect();
    if lines.is_empty() {
        return String::new();
    }
    lines.sort();
    lines.join("\n") + "\n"
}

/// Runs `omnilint files --config <path>` on the given files with a `PATH`
/// that has no linter tools.
///
/// Asserts that omnilint exits with the given status code.
pub fn run_with_config_flag(files: &[&str], config_path: &str, code: i32) -> String {
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let mut command = cmd
        .current_dir(fixtures_dir())
        .env_remove("OMNILINT_CONFIG")
        .arg("files")
        .arg("--config")
        .arg(config_path);
    for file in files {
        command = command.arg(file);
    }
    command = command.env("PATH", "/nonexistent");
    let output = command.assert().code(code).stdout("");
    let mut lines: Vec<String> = String::from_utf8_lossy(&output.get_output().stderr)
        .lines()
        .map(Into::into)
        .collect();
    if lines.is_empty() {
        return String::new();
    }
    lines.sort();
    lines.join("\n") + "\n"
}

fn run_command(
    subcommand: &str,
    files: &[&str],
    envs: &[(&str, &str)],
    code: i32,
    args: &[&str],
) -> String {
    run_command_impl(subcommand, files, envs, code, args, false)
}

/// Like [`run_command`], but always removes `OMNILINT_CONFIG` so that linters
/// are resolved from the `PATH` (which may be empty in the isolation tests)
/// instead of from a configured nix path.
fn run_command_no_config(
    subcommand: &str,
    files: &[&str],
    envs: &[(&str, &str)],
    code: i32,
    args: &[&str],
) -> String {
    run_command_impl(subcommand, files, envs, code, args, true)
}

fn run_command_impl(
    subcommand: &str,
    files: &[&str],
    envs: &[(&str, &str)],
    code: i32,
    args: &[&str],
    remove_config: bool,
) -> String {
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let mut command = cmd.current_dir(fixtures_dir()).arg(subcommand);
    if remove_config {
        command = command.env_remove("OMNILINT_CONFIG");
    }
    for file in files {
        command = command.arg(file);
    }
    for arg in args {
        command = command.arg(arg);
    }
    for (key, value) in envs {
        command = command.env(key, value);
    }
    let output = command.assert().code(code).stdout("");
    let mut lines: Vec<String> = String::from_utf8_lossy(&output.get_output().stderr)
        .lines()
        .map(Into::into)
        .collect();
    if lines.is_empty() {
        return String::new();
    }
    lines.sort();
    lines.join("\n") + "\n"
}

/// Runs `omnilint inventory` and returns its stderr.
///
/// Asserts that omnilint exits with status 0.
pub fn run_inventory() -> String {
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let command = cmd
        .current_dir(fixtures_dir())
        .env_remove("OMNILINT_CONFIG")
        .arg("inventory");
    let output = command.assert().code(0).stdout("");
    String::from_utf8_lossy(&output.get_output().stderr).to_string()
}

/// Runs `omnilint inventory` from a temporary directory with the given config
/// and returns its stderr.
///
/// Asserts that omnilint exits with status 0.
pub fn run_inventory_with_config(config_contents: &str) -> String {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("omnilint.toml"), config_contents).unwrap();
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let command = cmd
        .current_dir(tmp.path())
        .env_remove("OMNILINT_CONFIG")
        .arg("inventory");
    let output = command.assert().code(0).stdout("");
    String::from_utf8_lossy(&output.get_output().stderr).to_string()
}

/// Runs `omnilint inventory` from a temporary directory with the given config
/// and a `PATH` that contains no linter tools.
///
/// Asserts that omnilint exits with the given status code.
pub fn run_inventory_with_config_and_empty_path(config_contents: &str, code: i32) -> String {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("omnilint.toml"), config_contents).unwrap();
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let command = cmd
        .current_dir(tmp.path())
        .env_remove("OMNILINT_CONFIG")
        .env("PATH", "/nonexistent")
        .arg("inventory");
    let output = command.assert().code(code).stdout("");
    String::from_utf8_lossy(&output.get_output().stderr).to_string()
}

/// Runs `omnilint inventory` with the given extra args and returns its stderr.
///
/// Asserts that omnilint exits with the given status code.
pub fn run_inventory_with_args(args: &[&str], code: i32) -> String {
    let mut cmd = Command::cargo_bin("omnilint").unwrap();
    let mut command = cmd
        .current_dir(fixtures_dir())
        .env_remove("OMNILINT_CONFIG");
    for arg in args {
        command = command.arg(arg);
    }
    command = command.arg("inventory");
    let output = command.assert().code(code).stdout("");
    String::from_utf8_lossy(&output.get_output().stderr).to_string()
}
