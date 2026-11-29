use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

pub struct Fixture {
    _temp: TempDir,
    pub repo: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let temp = tempfile::tempdir().expect("create temporary fixture");
        let repo = temp.path().join("受管仓库");
        std::fs::create_dir_all(&repo).expect("create fixture repository");
        run_git(&repo, &["init", "-b", "main"]);
        run_git(&repo, &["config", "user.name", "BranchPad Test"]);
        run_git(
            &repo,
            &["config", "user.email", "branchpad@example.invalid"],
        );
        Self { _temp: temp, repo }
    }

    pub fn committed() -> Self {
        let fixture = Self::new();
        std::fs::write(fixture.repo.join("context.txt"), "virtual fixture\n")
            .expect("write fixture file");
        fixture.git(&["add", "context.txt"]);
        fixture.git(&["commit", "-m", "fixture initial commit"]);
        fixture
    }

    pub fn git(&self, arguments: &[&str]) -> String {
        run_git(&self.repo, arguments)
    }

    pub fn status(&self) -> String {
        self.git(&["status", "--porcelain"])
    }
}

fn run_git(repository: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(arguments)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .expect("run fixture Git command");
    assert!(
        output.status.success(),
        "git {arguments:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("fixture output is UTF-8")
        .trim_end()
        .to_owned()
}
