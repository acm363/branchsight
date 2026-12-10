#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use branchsight::api;
use branchsight::config::Config;
use branchsight::url::encode;
use serde_json::Value;

static NEXT: AtomicUsize = AtomicUsize::new(0);

pub struct Sandbox(pub PathBuf);

impl Sandbox {
    pub fn new() -> Sandbox {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("branchsight-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Sandbox(if cfg!(windows) { dir } else { dir.canonicalize().unwrap() })
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub struct Reply {
    pub status: u16,
    pub content_type: String,
    pub body: String,
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = git_command(dir, args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

pub fn git_succeeds(dir: &Path, args: &[&str]) -> bool {
    git_command(dir, args).output().unwrap().status.success()
}

fn git_command(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false"])
        .args(["-c", "tag.gpgsign=false", "-c", "init.defaultBranch=main", "-c", "core.hooksPath=/dev/null"])
        .args(args);
    command
}

pub fn init(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q"]);
    identify(dir);
}

fn identify(dir: &Path) {
    for (key, value) in [("user.name", "Test"), ("user.email", "test@example.com"), ("commit.gpgsign", "false"), ("core.autocrlf", "false")] {
        git(dir, &["config", key, value]);
    }
}

pub fn commit(dir: &Path, file: &str, message: &str) -> String {
    if let Some(parent) = dir.join(file).parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(dir.join(file), format!("{message}\n")).unwrap();
    git(dir, &["add", file]);
    commit_staged(dir, message)
}

pub fn commit_all(dir: &Path, message: &str) -> String {
    git(dir, &["add", "-A"]);
    commit_staged(dir, message)
}

fn commit_staged(dir: &Path, message: &str) -> String {
    git(dir, &["commit", "-q", "-m", message]);
    git(dir, &["rev-parse", "HEAD"])
}

pub fn clone(sb: &Sandbox, origin: &Path, name: &str) -> PathBuf {
    let target = sb.path(name);
    git(&sb.0, &["clone", "-q", origin.to_str().unwrap(), target.to_str().unwrap()]);
    identify(&target);
    target
}

pub struct Server(Arc<Config>);

pub fn start(roots: Vec<PathBuf>, default_repo: Option<PathBuf>) -> Server {
    Server(Arc::new(Config { roots, default_repo, confine: true }))
}

pub fn reply(server: &Server, path: &str) -> Reply {
    let r = api::respond(&server.0, false, path);
    Reply { status: r.status, content_type: r.content_type.to_owned(), body: r.body }
}

pub fn get(server: &Server, path: &str) -> (u16, String) {
    let r = reply(server, path);
    (r.status, r.body)
}

pub fn post(server: &Server, path: &str) -> (u16, String) {
    let r = api::respond(&server.0, true, path);
    (r.status, r.body)
}

pub fn json(server: &Server, path: &str) -> Value {
    let (status, body) = get(server, path);
    assert_eq!(status, 200, "{path}: {body}");
    serde_json::from_str(&body).unwrap()
}

pub fn repo_query(repo: &Path) -> String {
    format!("repo={}", encode(&repo.to_string_lossy()))
}

pub fn subjects(log: &Value) -> Vec<String> {
    log["commits"].as_array().unwrap().iter().map(|c| c["s"].as_str().unwrap().to_owned()).collect()
}

pub fn file<'a>(files: &'a Value, path: &str) -> &'a Value {
    files.as_array().unwrap().iter().find(|f| f["path"] == path).unwrap_or_else(|| panic!("{path} in {files}"))
}

pub fn paths(files: &Value) -> Vec<String> {
    files.as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap().to_owned()).collect()
}
