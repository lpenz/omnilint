// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

//! Regression test for the bound on the number of files whose linters run
//! concurrently in the `repository` subcommand.
//!
//! Without the bound, a large repository spawns a linter process for every
//! file at once, which can exhaust the open-file limit of the process.

#![cfg(unix)]

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Must match `MAX_CONCURRENT_FILES` in `src/lib.rs`.
const MAX_CONCURRENT_FILES: usize = 16;

/// Number of files in the test repository. Must be well above the bound so
/// that the limit is actually exercised.
const NUM_FILES: usize = 64;

/// Writes a fake `yamllint` that blocks until a `release` file appears, so
/// that the test can count how many linter processes were started.
fn write_blocking_yamllint(bin: &Path, state: &Path) {
    let started = state.join("started");
    let release = state.join("release");
    let script = format!(
        "#!/bin/sh\n\
         echo $$ >> '{started}'\n\
         while [ ! -e '{release}' ]; do sleep 0.01; done\n",
        started = started.display(),
        release = release.display(),
    );
    fs::write(bin.join("yamllint"), script).unwrap();
    fs::set_permissions(bin.join("yamllint"), fs::Permissions::from_mode(0o755)).unwrap();
}

fn wait_for_started(started: &Path, child: &mut std::process::Child, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    while !started.exists() {
        if let Ok(Some(status)) = child.try_wait() {
            panic!("omnilint exited before starting any linter: {status}");
        }
        if Instant::now() > deadline {
            child.kill().ok();
            panic!("timed out waiting for the first linter to start");
        }
        sleep(Duration::from_millis(10));
    }
}

#[test]
fn repository_bounds_concurrent_linters() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    let state = tmp.path().join("state");
    for dir in [&repo, &bin, &state] {
        fs::create_dir_all(dir).unwrap();
    }

    for i in 0..NUM_FILES {
        fs::write(repo.join(format!("file{i}.yaml")), "---\n").unwrap();
    }
    common::init_git_repo(&repo);

    write_blocking_yamllint(&bin, &state);

    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_omnilint"))
        .current_dir(&repo)
        .env("PATH", path)
        .env_remove("OMNILINT_CONFIG")
        .arg("repository")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let started = state.join("started");
    wait_for_started(&started, &mut child, Duration::from_secs(30));
    // Give the remaining allowed linters time to start. The fake linters
    // block until released, so none of them can finish during this window.
    sleep(Duration::from_millis(500));

    let running = fs::read_to_string(&started).unwrap().lines().count();
    assert!(
        running <= MAX_CONCURRENT_FILES,
        "{running} linters were started concurrently, expected at most {MAX_CONCURRENT_FILES}"
    );
    assert!(
        running > 1,
        "expected linters to run in parallel, but only {running} started"
    );

    // Let all the fake linters (including those started later) finish.
    fs::write(state.join("release"), "").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "omnilint failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
